//! Voice writing through Windows' own on-device speech recognizer.
//!
//! The microphone audio never leaves this PC: Windows.Media.SpeechRecognition
//! turns it into text locally. A finished sentence is typed into whichever
//! document the writer is looking at, using the same focus-restore + synthetic
//! Unicode path as sending text from the floating bar. Nothing here is stored,
//! logged or learned, and no audio is recorded to disk.
//!
//! Windows ships speech engines only for a fixed set of languages. English is
//! available on almost every PC; বাংলা needs a Bengali speech engine. When the
//! engine for the chosen language is missing the start command fails with the
//! engines that are actually installed, so the bar can say what is wrong
//! instead of silently listening in the wrong language.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// Set while a recognition loop is running.
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Bumped on every start and stop, so a loop that is still waiting on the
/// microphone cannot insert text after the writer pressed stop.
static SESSION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct VoiceState {
    state: &'static str,
    message: String,
}

fn emit(app: &AppHandle, state: &'static str, message: impl Into<String>) {
    let _ = app.emit(
        "lekhok-voice-state",
        VoiceState {
            state,
            message: message.into(),
        },
    );
}

struct Resolved {
    tag: String,
    label: String,
}

/// Start listening. Returns the language that will be listened for, for the
/// bar's status line. The microphone opens on a worker thread so the command
/// never blocks the UI.
#[tauri::command]
pub fn desktop_voice_start(app: AppHandle, language: String) -> Result<String, String> {
    #[cfg(windows)]
    {
        start_impl(&app, &language)
    }
    #[cfg(not(windows))]
    {
        let _ = (app, language);
        Err("Voice writing is implemented on Windows only.".to_string())
    }
}

#[tauri::command]
pub fn desktop_voice_stop(app: AppHandle) {
    ACTIVE.store(false, Ordering::SeqCst);
    SESSION.fetch_add(1, Ordering::SeqCst);
    emit(&app, "idle", String::new());
}

#[cfg(windows)]
fn start_impl(app: &AppHandle, requested: &str) -> Result<String, String> {
    if ACTIVE.load(Ordering::SeqCst) {
        return Ok(String::new());
    }
    let resolved = resolve_language(requested)?;
    let session = SESSION.fetch_add(1, Ordering::SeqCst) + 1;
    ACTIVE.store(true, Ordering::SeqCst);
    // Hand focus back to the document before the microphone opens, so the
    // recognized words are typed where the writer is working instead of into
    // the floating bar.
    crate::focus_previous_app();
    let handle = app.clone();
    let tag = resolved.tag.clone();
    let label = resolved.label.clone();
    std::thread::spawn(move || run(handle, tag, label, session));
    Ok(resolved.label)
}

#[cfg(windows)]
fn resolve_language(requested: &str) -> Result<Resolved, String> {
    use windows::Media::SpeechRecognition::SpeechRecognizer;

    let engines = supported_tags();
    if engines.is_empty() {
        return Err(
            "Windows did not report any speech engine. Add a speech language under \
             Settings → Time & language → Language & region, then try again."
                .to_string(),
        );
    }

    let preferred: &[&str] = match requested {
        "bengali" => &["bn-IN", "bn-BD", "bn"],
        "english" => &["en-US", "en-GB", "en-IN", "en-AU", "en-CA"],
        _ => &[],
    };

    let tag = if preferred.is_empty() {
        // Auto: follow Windows' own dictation language.
        let system = SpeechRecognizer::SystemSpeechLanguage()
            .ok()
            .and_then(|language| language.LanguageTag().ok())
            .map(|tag| tag.to_string_lossy())
            .filter(|tag| {
                engines
                    .iter()
                    .any(|engine| engine.eq_ignore_ascii_case(tag))
            });
        system.unwrap_or_else(|| engines[0].clone())
    } else {
        preferred
            .iter()
            .find_map(|wanted| {
                engines
                    .iter()
                    .find(|engine| engine.eq_ignore_ascii_case(wanted))
                    .cloned()
            })
            .or_else(|| {
                let prefix = preferred[0].split('-').next().unwrap_or_default();
                engines
                    .iter()
                    .find(|engine| engine.starts_with(prefix))
                    .cloned()
            })
            .ok_or_else(|| missing_engine(requested, &engines))?
    };

    // The tag came from the engine list, so it is a well-formed language tag.
    Ok(Resolved {
        label: label_for(&tag),
        tag,
    })
}

#[cfg(windows)]
fn missing_engine(requested: &str, engines: &[String]) -> String {
    let name = if requested == "bengali" {
        "Bengali (বাংলা)"
    } else {
        "English"
    };
    let installed = engines.join(", ");
    if requested == "bengali" {
        format!(
            "No Bengali speech engine is installed, so voice writing cannot listen in বাংলা yet. \
             Windows speech engines on this PC: {installed}. Add বাংলা with its Speech feature \
             under Settings → Time & language → Language & region if your Windows edition offers it."
        )
    } else {
        format!(
            "No {name} speech engine is installed. Windows speech engines on this PC: {installed}. \
             Add the language with its Speech feature under Settings → Time & language → \
             Language & region, then try again."
        )
    }
}

#[cfg(windows)]
fn label_for(tag: &str) -> String {
    match tag {
        "en-US" => "English (US)".to_string(),
        "en-GB" => "English (UK)".to_string(),
        "en-IN" => "English (India)".to_string(),
        "bn-IN" => "বাংলা (ভারত)".to_string(),
        "bn-BD" => "বাংলা (বাংলাদেশ)".to_string(),
        other => other.to_string(),
    }
}

#[cfg(windows)]
fn supported_tags() -> Vec<String> {
    use windows::Media::SpeechRecognition::SpeechRecognizer;

    let mut tags = Vec::new();
    let Ok(languages) = SpeechRecognizer::SupportedTopicLanguages() else {
        return tags;
    };
    let size = languages.Size().unwrap_or(0);
    for index in 0..size {
        if let Ok(language) = languages.GetAt(index) {
            if let Ok(tag) = language.LanguageTag() {
                tags.push(tag.to_string_lossy());
            }
        }
    }
    tags
}

#[cfg(windows)]
fn run(app: AppHandle, tag: String, label: String, session: u64) {
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    // WinRT activation is apartment-aware and this is a fresh worker thread.
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }

    let recognizer = match build(&tag) {
        Ok(recognizer) => recognizer,
        Err(message) => {
            ACTIVE.store(false, Ordering::SeqCst);
            emit(&app, "error", message);
            return;
        }
    };

    emit(&app, "listening", format!("Listening in {label}"));
    // A failure message must stay on screen; an "idle" event would clear it.
    let mut failed = false;

    while ACTIVE.load(Ordering::SeqCst) && SESSION.load(Ordering::SeqCst) == session {
        let operation = match recognizer.RecognizeAsync() {
            Ok(operation) => operation,
            Err(error) => {
                failed = true;
                emit(
                    &app,
                    "error",
                    format!("The microphone could not start: {error}"),
                );
                break;
            }
        };
        let result = match operation.join() {
            Ok(result) => result,
            Err(error) => {
                if !ACTIVE.load(Ordering::SeqCst) || SESSION.load(Ordering::SeqCst) != session {
                    break;
                }
                failed = true;
                emit(&app, "error", format!("Voice recognition stopped: {error}"));
                break;
            }
        };
        // Stop was pressed while this sentence was being recognized. Dropping
        // the result keeps the writer in control of what gets typed.
        if !ACTIVE.load(Ordering::SeqCst) || SESSION.load(Ordering::SeqCst) != session {
            break;
        }

        let status = result
            .Status()
            .unwrap_or(windows::Media::SpeechRecognition::SpeechRecognitionResultStatus::Unknown);
        use windows::Media::SpeechRecognition::SpeechRecognitionResultStatus as Status;
        if status == Status::Success {
            let text = result
                .Text()
                .map(|text| text.to_string_lossy())
                .unwrap_or_default();
            let text = text.trim();
            if !text.is_empty() {
                if let Err(message) = crate::send_unicode(&format!("{text} ")) {
                    failed = true;
                    emit(&app, "error", message);
                    break;
                }
                emit(&app, "inserted", String::new());
            }
        } else if status == Status::UserCanceled {
            break;
        } else if status == Status::MicrophoneUnavailable {
            failed = true;
            emit(
                &app,
                "error",
                "Windows cannot reach the microphone. Check Settings → Privacy & security → Microphone, then try again.",
            );
            break;
        } else if status == Status::TopicLanguageNotSupported
            || status == Status::GrammarLanguageMismatch
        {
            failed = true;
            emit(
                &app,
                "error",
                "The speech engine rejected this language. Add its Speech pack under Settings → Time & language → Language & region.",
            );
            break;
        }
        // No speech, a pause, or poor audio: keep listening.
    }

    ACTIVE.store(false, Ordering::SeqCst);
    if !failed {
        emit(&app, "idle", String::new());
    }
}

#[cfg(windows)]
fn build(tag: &str) -> Result<windows::Media::SpeechRecognition::SpeechRecognizer, String> {
    use windows::core::{Interface, HSTRING};
    use windows::Globalization::Language as WinLanguage;
    use windows::Media::SpeechRecognition::{
        ISpeechRecognitionConstraint, SpeechRecognitionResultStatus, SpeechRecognitionScenario,
        SpeechRecognitionTopicConstraint, SpeechRecognizer,
    };

    let language = WinLanguage::CreateLanguage(&HSTRING::from(tag))
        .map_err(|error| format!("Windows rejected the language tag {tag}: {error}"))?;
    let recognizer = SpeechRecognizer::Create(&language)
        .map_err(|error| format!("The {tag} speech engine could not start: {error}"))?;
    let constraint = SpeechRecognitionTopicConstraint::Create(
        SpeechRecognitionScenario::Dictation,
        &HSTRING::from("Lekhok dictation"),
    )
    .map_err(|error| error.to_string())?;
    let constraint: ISpeechRecognitionConstraint = constraint
        .cast()
        .map_err(|error| format!("The dictation constraint is unavailable: {error}"))?;
    recognizer
        .Constraints()
        .map_err(|error| error.to_string())?
        .Append(&constraint)
        .map_err(|error| error.to_string())?;
    let compiled = recognizer
        .CompileConstraintsAsync()
        .map_err(|error| error.to_string())?
        .join()
        .map_err(|error| format!("The speech engine could not prepare dictation: {error}"))?;
    let status = compiled
        .Status()
        .unwrap_or(SpeechRecognitionResultStatus::Unknown);
    if status != SpeechRecognitionResultStatus::Success {
        return Err(format!(
            "The speech engine could not prepare dictation ({status:?}). The language pack may be incomplete."
        ));
    }
    Ok(recognizer)
}
