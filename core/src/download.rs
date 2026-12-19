//! Resumable HTTPS download transport shared by desktop model, dictionary and
//! update downloads.
//!
//! The regular AI transport uses a bounded total request deadline. Large model
//! downloads must instead tolerate long transfers as long as the connection
//! keeps making progress, so this module builds its own agent with connect,
//! per-read and per-write timeouts and no overall deadline. Transient failures
//! resume from a `.part` file with an HTTP Range request after validating the
//! server's 206 response; a server that ignores Range restarts safely from 0.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

const READ_CHUNK: usize = 64 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);

/// Everything a download operation needs. Use [`DownloadOptions::new`] and
/// override only the fields a caller cares about.
pub struct DownloadOptions<'a> {
    pub url: &'a str,
    pub final_path: &'a Path,
    pub part_path: &'a Path,
    pub max_bytes: u64,
    pub expected_bytes: Option<u64>,
    pub expected_sha256: Option<&'a str>,
    pub user_agent: &'a str,
    pub max_attempts: u32,
    pub retry_backoff: Duration,
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub cancel: Option<&'a AtomicBool>,
}

impl<'a> DownloadOptions<'a> {
    pub fn new(url: &'a str, final_path: &'a Path, part_path: &'a Path, max_bytes: u64) -> Self {
        Self {
            url,
            final_path,
            part_path,
            max_bytes,
            expected_bytes: None,
            expected_sha256: None,
            user_agent: "Lekhok",
            max_attempts: 4,
            retry_backoff: Duration::from_millis(300),
            connect_timeout: Duration::from_secs(30),
            read_timeout: Duration::from_secs(45),
            write_timeout: Duration::from_secs(30),
            cancel: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadOutcome {
    pub bytes: u64,
    pub attempts: u32,
    pub resumed_from: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadError {
    Cancelled,
    Timeout,
    Interrupted,
    HttpStatus(u16),
    Io(String),
    TooLarge,
    SizeMismatch { got: u64, expected: u64 },
    ChecksumMismatch,
    InvalidResponse,
}

impl fmt::Display for DownloadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => write!(formatter, "Download cancelled."),
            Self::Timeout => write!(
                formatter,
                "The download timed out because the connection stalled. Check your connection and try again."
            ),
            Self::Interrupted => write!(
                formatter,
                "The download connection was interrupted. Check your connection and try again."
            ),
            Self::HttpStatus(status) => {
                write!(formatter, "The download server returned HTTP {status}.")
            }
            Self::Io(message) => write!(formatter, "Could not save the download: {message}"),
            Self::TooLarge => write!(formatter, "The download is larger than allowed."),
            Self::SizeMismatch { got, expected } => write!(
                formatter,
                "The download is {got} bytes, expected {expected} bytes."
            ),
            Self::ChecksumMismatch => {
                write!(formatter, "The download failed SHA-256 verification.")
            }
            Self::InvalidResponse => {
                write!(formatter, "The download server returned an invalid response.")
            }
        }
    }
}

impl std::error::Error for DownloadError {}

fn cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::SeqCst))
}

fn cleanup_part(part_path: &Path) {
    let _ = fs::remove_file(part_path);
}

fn sleep_cancellable(duration: Duration, cancel: Option<&AtomicBool>) {
    let mut remaining = duration;
    while !remaining.is_zero() {
        if cancelled(cancel) {
            return;
        }
        let slice = remaining.min(Duration::from_millis(50));
        std::thread::sleep(slice);
        remaining = remaining.saturating_sub(slice);
    }
}

fn build_agent(options: &DownloadOptions<'_>) -> ureq::Agent {
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(options.connect_timeout)
        .timeout_read(options.read_timeout)
        .timeout_write(options.write_timeout);
    if let Some(proxy) = crate::ai::proxy() {
        if let Ok(proxy) = ureq::Proxy::new(&proxy.url()) {
            builder = builder.proxy(proxy);
        }
    }
    builder.build()
}

fn transport_error(error: &ureq::Transport) -> DownloadError {
    let text = error.to_string().to_ascii_lowercase();
    if text.contains("timed out") || text.contains("timeout") {
        DownloadError::Timeout
    } else {
        DownloadError::Interrupted
    }
}

fn read_error(error: &std::io::Error) -> DownloadError {
    if matches!(
        error.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    ) {
        DownloadError::Timeout
    } else {
        DownloadError::Interrupted
    }
}

fn transient_status(status: u16) -> bool {
    status == 408 || status == 429 || (500..=599).contains(&status)
}

fn parse_content_range(value: &str) -> Option<(u64, u64, Option<u64>)> {
    let rest = value.trim().strip_prefix("bytes ")?;
    let (range, total) = rest.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let start: u64 = start.trim().parse().ok()?;
    let end: u64 = end.trim().parse().ok()?;
    if end < start {
        return None;
    }
    let total = match total.trim() {
        "*" => None,
        value => Some(value.parse::<u64>().ok()?),
    };
    if let Some(total) = total {
        if end >= total {
            return None;
        }
    }
    Some((start, end, total))
}

fn verify_sha256(path: &Path, expected: &str) -> Result<bool, DownloadError> {
    let mut file = File::open(path).map_err(|error| DownloadError::Io(error.to_string()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; READ_CHUNK];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| DownloadError::Io(error.to_string()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(actual.eq_ignore_ascii_case(expected))
}

fn finalize(part_path: &Path, final_path: &Path) -> Result<(), DownloadError> {
    if let Some(parent) = final_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|error| DownloadError::Io(error.to_string()))?;
        }
    }
    let _ = fs::remove_file(final_path);
    fs::rename(part_path, final_path).map_err(|error| DownloadError::Io(error.to_string()))
}

/// Download `options.url` to `options.final_path` using `options.part_path` for
/// resumable progress. Returns only after `expected_bytes` (when supplied) and
/// `expected_sha256` (when supplied) match. The partial file is removed on
/// cancellation and final failure; it is kept between retry attempts.
pub fn download_to_file(
    options: &DownloadOptions<'_>,
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<DownloadOutcome, DownloadError> {
    if options.max_attempts == 0 {
        return Err(DownloadError::InvalidResponse);
    }
    if let Some(expected) = options.expected_bytes {
        if expected > options.max_bytes {
            return Err(DownloadError::TooLarge);
        }
    }
    let agent = build_agent(options);
    let mut attempts = 0u32;
    let mut resumed_from = None;
    let mut last_error = DownloadError::Interrupted;

    loop {
        if cancelled(options.cancel) {
            cleanup_part(options.part_path);
            return Err(DownloadError::Cancelled);
        }
        if attempts >= options.max_attempts {
            cleanup_part(options.part_path);
            return Err(last_error);
        }
        attempts += 1;

        let mut offset = fs::metadata(options.part_path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if offset > options.max_bytes
            || options
                .expected_bytes
                .is_some_and(|expected| offset > expected)
        {
            cleanup_part(options.part_path);
            offset = 0;
        }
        if resumed_from.is_none() {
            resumed_from = Some(offset);
        }

        // A complete `.part` from an interrupted verification can be checked
        // without another request.
        if let Some(expected) = options.expected_bytes {
            if offset == expected {
                let matches = match options.expected_sha256 {
                    Some(hash) => verify_sha256(options.part_path, hash)?,
                    None => true,
                };
                if matches {
                    finalize(options.part_path, options.final_path)?;
                    return Ok(DownloadOutcome {
                        bytes: expected,
                        attempts,
                        resumed_from: resumed_from.unwrap_or(0),
                    });
                }
                cleanup_part(options.part_path);
                offset = 0;
                last_error = DownloadError::ChecksumMismatch;
                if attempts < options.max_attempts {
                    sleep_cancellable(options.retry_backoff, options.cancel);
                    continue;
                }
                reject(options.part_path, last_error.clone())?;
            }
        }

        let mut request = agent.get(options.url).set("Accept-Encoding", "identity");
        if !options.user_agent.trim().is_empty() {
            request = request.set("User-Agent", options.user_agent.trim());
        }
        if offset > 0 {
            request = request.set("Range", &format!("bytes={offset}-"));
        }

        let response = match request.call() {
            Ok(response) => response,
            Err(ureq::Error::Status(status, response)) => {
                drop(response);
                if status == 416 && offset > 0 {
                    cleanup_part(options.part_path);
                    last_error = DownloadError::SizeMismatch {
                        got: offset,
                        expected: options.expected_bytes.unwrap_or(0),
                    };
                } else if status == 416 {
                    cleanup_part(options.part_path);
                    return Err(DownloadError::HttpStatus(416));
                } else if transient_status(status) {
                    last_error = DownloadError::HttpStatus(status);
                } else {
                    cleanup_part(options.part_path);
                    return Err(DownloadError::HttpStatus(status));
                }
                if attempts < options.max_attempts {
                    sleep_cancellable(
                        options.retry_backoff.saturating_mul(attempts),
                        options.cancel,
                    );
                    continue;
                }
                cleanup_part(options.part_path);
                return Err(last_error);
            }
            Err(ureq::Error::Transport(error)) => {
                last_error = transport_error(&error);
                if attempts < options.max_attempts {
                    sleep_cancellable(
                        options.retry_backoff.saturating_mul(attempts),
                        options.cancel,
                    );
                    continue;
                }
                cleanup_part(options.part_path);
                return Err(last_error);
            }
        };

        let status = response.status();
        let header_length = response
            .header("Content-Length")
            .and_then(|value| value.trim().parse::<u64>().ok());
        let content_range = response
            .header("Content-Range")
            .and_then(parse_content_range);

        let (append, total_hint) = if status == 200 {
            if offset > 0 {
                // The server ignored Range: truncate and safely restart.
                offset = 0;
            }
            let total = options.expected_bytes.or(header_length).unwrap_or(0);
            if total > options.max_bytes {
                cleanup_part(options.part_path);
                return Err(DownloadError::TooLarge);
            }
            (false, total)
        } else if status == 206 {
            if offset == 0 {
                cleanup_part(options.part_path);
                return Err(DownloadError::InvalidResponse);
            }
            let Some((start, end, total)) = content_range else {
                cleanup_part(options.part_path);
                return Err(DownloadError::InvalidResponse);
            };
            if start != offset {
                cleanup_part(options.part_path);
                return Err(DownloadError::InvalidResponse);
            }
            if let Some(total) = total {
                if total > options.max_bytes
                    || options
                        .expected_bytes
                        .is_some_and(|expected| total != expected)
                {
                    cleanup_part(options.part_path);
                    return Err(DownloadError::TooLarge);
                }
            }
            let total = options.expected_bytes.or(total).unwrap_or(0);
            let _ = end;
            (true, total)
        } else {
            cleanup_part(options.part_path);
            return Err(DownloadError::InvalidResponse);
        };

        let mut file = if append {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(options.part_path)
                .map_err(|error| DownloadError::Io(error.to_string()))?
        } else {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(options.part_path)
                .map_err(|error| DownloadError::Io(error.to_string()))?
        };
        let mut reader = response.into_reader();
        let mut buffer = [0u8; READ_CHUNK];
        let mut downloaded = offset;
        let mut retry_after_attempt = false;
        let mut last_emit: Option<Instant> = None;

        loop {
            if cancelled(options.cancel) {
                drop(file);
                cleanup_part(options.part_path);
                return Err(DownloadError::Cancelled);
            }
            let read = match reader.read(&mut buffer) {
                Ok(read) => read,
                Err(error) => {
                    if cancelled(options.cancel) {
                        drop(file);
                        cleanup_part(options.part_path);
                        return Err(DownloadError::Cancelled);
                    }
                    last_error = read_error(&error);
                    retry_after_attempt = true;
                    break;
                }
            };
            if read == 0 {
                break;
            }
            downloaded = match downloaded.checked_add(read as u64) {
                Some(value) => value,
                None => {
                    drop(file);
                    cleanup_part(options.part_path);
                    return Err(DownloadError::TooLarge);
                }
            };
            if downloaded > options.max_bytes {
                drop(file);
                cleanup_part(options.part_path);
                return Err(DownloadError::TooLarge);
            }
            if let Some(expected) = options.expected_bytes {
                if downloaded > expected {
                    drop(file);
                    cleanup_part(options.part_path);
                    return Err(DownloadError::SizeMismatch {
                        got: downloaded,
                        expected,
                    });
                }
            }
            file.write_all(&buffer[..read])
                .map_err(|error| DownloadError::Io(error.to_string()))?;
            let now = Instant::now();
            if last_emit.is_none_or(|at| now.duration_since(at) >= PROGRESS_INTERVAL) {
                on_progress(downloaded, total_hint);
                last_emit = Some(now);
            }
        }

        if retry_after_attempt {
            if let Err(error) = file.flush() {
                cleanup_part(options.part_path);
                return Err(DownloadError::Io(error.to_string()));
            }
            drop(file);
            if attempts < options.max_attempts {
                sleep_cancellable(
                    options.retry_backoff.saturating_mul(attempts),
                    options.cancel,
                );
                continue;
            }
            cleanup_part(options.part_path);
            return Err(last_error);
        }

        if let Err(error) = file.flush().and_then(|_| file.sync_all()) {
            drop(file);
            cleanup_part(options.part_path);
            return Err(DownloadError::Io(error.to_string()));
        }
        drop(file);

        let file_bytes = fs::metadata(options.part_path)
            .map(|metadata| metadata.len())
            .unwrap_or(downloaded);
        if let Some(expected) = options.expected_bytes {
            if file_bytes != expected {
                last_error = DownloadError::SizeMismatch {
                    got: file_bytes,
                    expected,
                };
                if attempts < options.max_attempts {
                    sleep_cancellable(
                        options.retry_backoff.saturating_mul(attempts),
                        options.cancel,
                    );
                    continue;
                }
                cleanup_part(options.part_path);
                return Err(last_error);
            }
        }
        if file_bytes > options.max_bytes {
            cleanup_part(options.part_path);
            return Err(DownloadError::TooLarge);
        }
        if let Some(hash) = options.expected_sha256 {
            if !verify_sha256(options.part_path, hash)? {
                cleanup_part(options.part_path);
                last_error = DownloadError::ChecksumMismatch;
                if attempts < options.max_attempts {
                    sleep_cancellable(
                        options.retry_backoff.saturating_mul(attempts),
                        options.cancel,
                    );
                    continue;
                }
                return Err(last_error);
            }
        }
        finalize(options.part_path, options.final_path)?;
        return Ok(DownloadOutcome {
            bytes: file_bytes,
            attempts,
            resumed_from: resumed_from.unwrap_or(0),
        });
    }
}

fn reject(part_path: &Path, error: DownloadError) -> Result<(), DownloadError> {
    cleanup_part(part_path);
    Err(error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    struct TestServer {
        url: String,
        range_requests: Arc<Mutex<Vec<Option<String>>>>,
        _handle: Option<thread::JoinHandle<()>>,
    }

    impl TestServer {
        fn start<F>(handler: F) -> Self
        where
            F: Fn(usize, Option<String>, &mut std::net::TcpStream) + Send + 'static,
        {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
            let address = listener.local_addr().expect("server address");
            let range_requests = Arc::new(Mutex::new(Vec::new()));
            let recorded = Arc::clone(&range_requests);
            let handle = thread::spawn(move || {
                let mut index = 0usize;
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else {
                        break;
                    };
                    index += 1;
                    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
                    let mut range = None;
                    let mut line = String::new();
                    while reader.read_line(&mut line).unwrap_or(0) > 0 {
                        let trimmed = line.trim_end_matches(['\r', '\n']);
                        if trimmed.is_empty() {
                            break;
                        }
                        if let Some(value) = trimmed
                            .strip_prefix("Range:")
                            .or_else(|| trimmed.strip_prefix("range:"))
                        {
                            range = Some(value.trim().to_string());
                        }
                        line.clear();
                    }
                    recorded.lock().unwrap().push(range.clone());
                    handler(index, range, &mut stream);
                }
            });
            Self {
                url: format!("http://{address}/model.gguf"),
                range_requests,
                _handle: Some(handle),
            }
        }

        fn requests(&self) -> Vec<Option<String>> {
            self.range_requests.lock().unwrap().clone()
        }
    }

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "lekhok-download-test-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn options<'a>(
        server: &'a TestServer,
        final_path: &'a Path,
        part_path: &'a Path,
        max_bytes: u64,
    ) -> DownloadOptions<'a> {
        let mut options = DownloadOptions::new(&server.url, final_path, part_path, max_bytes);
        options.user_agent = "Lekhok test";
        options.retry_backoff = Duration::from_millis(10);
        options.connect_timeout = Duration::from_secs(2);
        options.read_timeout = Duration::from_millis(200);
        options.write_timeout = Duration::from_millis(200);
        options
    }

    #[test]
    fn slow_stream_succeeds_past_the_idle_timeout() {
        let body = vec![b's'; 12 * 1024];
        let expected = body.clone();
        let server = TestServer::start(move |_, _, stream| {
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                expected.len()
            );
            stream.write_all(header.as_bytes()).unwrap();
            for chunk in expected.chunks(1024) {
                // Total transfer exceeds read_timeout, individual gaps do not.
                thread::sleep(Duration::from_millis(35));
                if stream.write_all(chunk).is_err() {
                    break;
                }
                let _ = stream.flush();
            }
        });
        let dir = temp_dir("slow");
        let final_path = dir.join("model.bin");
        let part_path = dir.join("model.part");
        let mut options = options(&server, &final_path, &part_path, body.len() as u64);
        options.max_attempts = 1;
        let outcome = download_to_file(&options, &mut |_, _| {}).expect("slow download");
        assert_eq!(outcome.bytes, body.len() as u64);
        assert_eq!(outcome.attempts, 1);
        assert_eq!(fs::read(&final_path).unwrap(), body);
        assert!(!part_path.exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn resumed_206_validates_range_and_matches_checksum() {
        let body: Vec<u8> = (0..4096u32).map(|value| (value % 251) as u8).collect();
        let expected = body.clone();
        let server = TestServer::start(move |index, range, stream| {
            let (start, end, status, extra) = if index == 1 {
                // Send only part of the body, then disconnect.
                (0usize, 1000usize, "200 OK", String::new())
            } else {
                let detail = range
                    .as_deref()
                    .and_then(|value| value.strip_prefix("bytes="))
                    .and_then(|value| value.trim_end_matches('-').parse::<usize>().ok())
                    .unwrap_or(0);
                (
                    detail,
                    expected.len(),
                    "206 Partial Content",
                    format!(
                        "Content-Range: bytes {}-{}/{}\r\n",
                        detail,
                        expected.len() - 1,
                        expected.len()
                    ),
                )
            };
            let length = end.saturating_sub(start);
            let header = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\n{extra}Connection: close\r\n\r\n"
            );
            stream.write_all(header.as_bytes()).unwrap();
            let slice = &expected[start..end.min(expected.len())];
            stream.write_all(slice).unwrap();
            let _ = stream.flush();
        });
        let dir = temp_dir("resume");
        let final_path = dir.join("model.bin");
        let part_path = dir.join("model.part");
        let hash = {
            let digest = Sha256::digest(&body);
            digest
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        };
        let mut options = options(&server, &final_path, &part_path, body.len() as u64);
        options.expected_bytes = Some(body.len() as u64);
        options.expected_sha256 = Some(&hash);
        options.max_attempts = 3;
        let outcome = download_to_file(&options, &mut |_, _| {}).expect("resumed download");
        assert_eq!(outcome.bytes, body.len() as u64);
        assert!(outcome.attempts >= 2);
        assert_eq!(fs::read(&final_path).unwrap(), body);
        let requests = server.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0], None);
        assert_eq!(requests[1].as_deref(), Some("bytes=1000-"));
        assert!(!part_path.exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn server_ignoring_range_restarts_safely_from_zero() {
        let body = vec![b'z'; 4096];
        let expected = body.clone();
        let server = TestServer::start(move |_, _, stream| {
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                expected.len()
            );
            stream.write_all(header.as_bytes()).unwrap();
            stream.write_all(&expected).unwrap();
            let _ = stream.flush();
        });
        let dir = temp_dir("ignore-range");
        let final_path = dir.join("model.bin");
        let part_path = dir.join("model.part");
        fs::write(&part_path, b"stale partial bytes").unwrap();
        let mut options = options(&server, &final_path, &part_path, body.len() as u64);
        options.expected_bytes = Some(body.len() as u64);
        options.max_attempts = 1;
        let outcome = download_to_file(&options, &mut |_, _| {}).expect("restarted download");
        assert_eq!(outcome.bytes, body.len() as u64);
        assert_eq!(fs::read(&final_path).unwrap(), body);
        let requests = server.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].as_deref(), Some("bytes=19-"));
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn stalled_server_returns_friendly_timeout_and_cleans_up() {
        let server = TestServer::start(|_, _, stream| {
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1024\r\nConnection: close\r\n\r\n");
            let _ = stream.write_all(&[b'x'; 16]);
            let _ = stream.flush();
            // Keep the socket open far longer than the 200 ms read timeout so a
            // loaded CI runner cannot close it (Interrupted/EOF) before the
            // timeout fires.
            thread::sleep(Duration::from_secs(5));
        });
        let dir = temp_dir("stall");
        let final_path = dir.join("model.bin");
        let part_path = dir.join("model.part");
        let mut options = options(&server, &final_path, &part_path, 4096);
        options.max_attempts = 1;
        let error = download_to_file(&options, &mut |_, _| {}).expect_err("stalled stream");
        assert_eq!(error, DownloadError::Timeout);
        let message = error.to_string();
        assert!(message.contains("stalled"), "{message}");
        assert!(!message.contains("timed out reading response"), "{message}");
        assert!(!part_path.exists());
        assert!(!final_path.exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn cancel_mid_download_stops_and_removes_partial() {
        let server = TestServer::start(|_, _, stream| {
            let header = b"HTTP/1.1 200 OK\r\nContent-Length: 65536\r\nConnection: close\r\n\r\n";
            let _ = stream.write_all(header);
            let chunk = [b'c'; 1024];
            for _ in 0..20 {
                if stream.write_all(&chunk).is_err() {
                    break;
                }
                let _ = stream.flush();
                thread::sleep(Duration::from_millis(10));
            }
        });
        let dir = temp_dir("cancel");
        let final_path = dir.join("model.bin");
        let part_path = dir.join("model.part");
        let mut options = options(&server, &final_path, &part_path, 65536);
        let cancel = AtomicBool::new(false);
        options.cancel = Some(&cancel);
        options.max_attempts = 1;
        let error = download_to_file(&options, &mut |_, _| {
            cancel.store(true, Ordering::SeqCst);
        })
        .expect_err("cancelled download");
        assert_eq!(error, DownloadError::Cancelled);
        assert!(!part_path.exists());
        assert!(!final_path.exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn size_and_checksum_mismatches_fail_closed() {
        let server = TestServer::start(|_, _, stream| {
            let body = vec![b'm'; 128];
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(header.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        });
        let dir = temp_dir("mismatch");
        let final_path = dir.join("model.bin");
        let part_path = dir.join("model.part");
        let mut size_options = options(&server, &final_path, &part_path, 4096);
        size_options.expected_bytes = Some(256);
        size_options.max_attempts = 2;
        let error = download_to_file(&size_options, &mut |_, _| {}).expect_err("size mismatch");
        assert_eq!(
            error,
            DownloadError::SizeMismatch {
                got: 128,
                expected: 256
            }
        );
        assert!(!part_path.exists());
        assert!(!final_path.exists());

        let zeros = "0".repeat(64);
        let mut hash_options = options(&server, &final_path, &part_path, 4096);
        hash_options.expected_bytes = Some(128);
        hash_options.expected_sha256 = Some(&zeros);
        hash_options.max_attempts = 1;
        let error = download_to_file(&hash_options, &mut |_, _| {}).expect_err("hash mismatch");
        assert_eq!(error, DownloadError::ChecksumMismatch);
        assert!(!part_path.exists());
        assert!(!final_path.exists());
        fs::remove_dir_all(dir).ok();
    }
}
