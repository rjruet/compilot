//! A small, local-only Windows icon for the caret-adjacent AI assistant entry point.
//!
//! The geometry API is platform-independent. Screen coordinates are physical
//! pixels; only [`IconOptions`] is expressed in logical pixels and scaled by the
//! caller-supplied [`Dpi`]. The Windows worker creates a layered, topmost tool
//! window with `WS_EX_NOACTIVATE`, so showing or clicking the icon does not move
//! focus away from the editor's caret.
//!
//! This crate does not read text, inspect another window's contents, install a
//! keyboard hook, or use the network. The host supplies the caret anchor, monitor
//! work area, ghost-overlay rectangle, DPI, and visibility policy. Click events
//! are delivered through a standard thread-safe channel.
//!
//! ```ignore
//! let (icon, events) = CaretIcon::new(CaretIconConfig::default())?;
//! icon.show_at(placement)?;
//! if let Ok(IconEvent::Clicked) = events.recv() {
//!     // Ask the host to open its assistant panel.
//! }
//! icon.close()?;
//! ```

use std::fmt;
use std::sync::mpsc;
use std::time::Duration;

mod geometry;
mod platform;

pub use geometry::{
    Dpi, GeometryError, IconOptions, IconPlacement, Point, Rect, VisibilityEligibility,
};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(2);

/// A solid sRGB colour used by the native icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    #[cfg(windows)]
    pub(crate) fn to_colorref(self) -> u32 {
        u32::from(self.red) | (u32::from(self.green) << 8) | (u32::from(self.blue) << 16)
    }
}

/// The two solid-colour appearances supported by the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
    /// Blue accent for light application surfaces.
    #[default]
    Light,
    /// Cyan accent for dark application surfaces.
    Dark,
}

impl Appearance {
    pub const fn color(self) -> Rgb {
        match self {
            Self::Light => Rgb::new(37, 99, 235),
            Self::Dark => Rgb::new(56, 189, 248),
        }
    }
}

/// Construction settings for the native window worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaretIconConfig {
    pub options: IconOptions,
    pub appearance: Appearance,
}

impl Default for CaretIconConfig {
    fn default() -> Self {
        Self {
            options: IconOptions::default(),
            appearance: Appearance::default(),
        }
    }
}

/// Events emitted by the native window worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconEvent {
    /// The user pressed and released the icon's mouse button.
    Clicked,
}

/// Receiver for [`IconEvent`]. It can be moved to a Tauri event-forwarding task.
pub type IconEventReceiver = mpsc::Receiver<IconEvent>;

/// Errors returned by the controller or its geometry contract.
#[derive(Debug)]
pub enum CaretIconError {
    Geometry(GeometryError),
    UnsupportedPlatform,
    ThreadSpawn(std::io::Error),
    Windows { operation: &'static str, code: u32 },
    WorkerStopped,
    CommandTimedOut,
}

impl fmt::Display for CaretIconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Geometry(error) => error.fmt(f),
            Self::UnsupportedPlatform => f.write_str("caret icon is supported only on Windows"),
            Self::ThreadSpawn(error) => write!(f, "could not start caret icon worker: {error}"),
            Self::Windows { operation, code } => {
                write!(f, "Windows API {operation} failed with code {code}")
            }
            Self::WorkerStopped => f.write_str("caret icon worker stopped"),
            Self::CommandTimedOut => f.write_str("caret icon worker did not answer in time"),
        }
    }
}

impl std::error::Error for CaretIconError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Geometry(error) => Some(error),
            Self::ThreadSpawn(error) => Some(error),
            _ => None,
        }
    }
}

impl From<GeometryError> for CaretIconError {
    fn from(error: GeometryError) -> Self {
        Self::Geometry(error)
    }
}

/// Thread-safe controller for one native caret icon.
///
/// The controller owns only a command sender. All Win32 calls run on the
/// worker thread, and the receiver returned by [`CaretIcon::new`] is the sole
/// public event path. Dropping the controller wakes and stops the worker.
pub struct CaretIcon {
    inner: platform::Handle,
}

impl CaretIcon {
    /// Starts the hidden native window and returns its event receiver.
    pub fn new(config: CaretIconConfig) -> Result<(Self, IconEventReceiver), CaretIconError> {
        config.options.physical_diameter(Dpi::STANDARD)?;
        let (inner, events) = platform::spawn(config)?;
        Ok((Self { inner }, events))
    }

    /// Shows the icon at the caret when [`VisibilityEligibility`] allows it.
    ///
    /// An ineligible placement hides the icon. Invalid geometry also hides the
    /// previous icon before returning an error, so a stale icon is never left
    /// at an old caret position.
    pub fn show_at(&self, placement: IconPlacement) -> Result<(), CaretIconError> {
        platform::show_at(&self.inner, placement)
    }

    /// Updates the anchor while preserving the current requested visibility.
    ///
    /// Use this for caret movement after [`CaretIcon::show_at`]. The host should
    /// send a new placement after monitor, work-area, DPI, or theme changes.
    pub fn update_position(&self, placement: IconPlacement) -> Result<(), CaretIconError> {
        platform::update_position(&self.inner, placement)
    }

    /// Hides the icon without destroying its window.
    pub fn hide(&self) -> Result<(), CaretIconError> {
        platform::hide(&self.inner)
    }

    /// Switches between the light and dark solid accent colours.
    pub fn set_appearance(&self, appearance: Appearance) -> Result<(), CaretIconError> {
        platform::set_appearance(&self.inner, appearance)
    }

    /// Switches the icon between the assistant sparkle and three busy dots.
    pub fn set_busy(&self, busy: bool) -> Result<(), CaretIconError> {
        platform::set_busy(&self.inner, busy)
    }

    /// Overrides the ring accent. `None` restores the light/dark default.
    pub fn set_accent(&self, accent: Rgb) -> Result<(), CaretIconError> {
        platform::set_accent(&self.inner, accent)
    }

    /// Stops the worker and destroys the native window. Repeated calls are safe.
    pub fn close(&self) -> Result<(), CaretIconError> {
        platform::close(&self.inner)
    }
}

impl Drop for CaretIcon {
    fn drop(&mut self) {
        // A queued WM_NULL wakes GetMessageW so the worker observes that the
        // command sender was dropped even when no other Windows message arrives.
        platform::wake(&self.inner);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearances_are_distinct_solid_colors() {
        assert_eq!(Appearance::Light.color(), Rgb::new(37, 99, 235));
        assert_eq!(Appearance::Dark.color(), Rgb::new(56, 189, 248));
        assert_ne!(Appearance::Light.color(), Appearance::Dark.color());
    }

    #[test]
    fn controller_and_event_receiver_are_send() {
        fn assert_send<T: Send>() {}
        assert_send::<CaretIcon>();
        assert_send::<IconEventReceiver>();
    }

    #[test]
    fn controller_is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<CaretIcon>();
    }

    #[test]
    fn click_events_cross_the_public_channel() {
        let (sender, receiver) = mpsc::channel();
        sender.send(IconEvent::Clicked).unwrap();
        assert_eq!(receiver.recv().unwrap(), IconEvent::Clicked);
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_fails_closed() {
        assert!(matches!(
            CaretIcon::new(CaretIconConfig::default()),
            Err(CaretIconError::UnsupportedPlatform)
        ));
    }
}
