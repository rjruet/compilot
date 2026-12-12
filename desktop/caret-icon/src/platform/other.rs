use std::sync::mpsc;

use crate::{Appearance, CaretIconConfig, CaretIconError, IconEventReceiver, IconPlacement};

pub(crate) struct Handle;

pub(crate) fn spawn(
    _config: CaretIconConfig,
) -> Result<(Handle, IconEventReceiver), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn show_at(_handle: &Handle, _placement: IconPlacement) -> Result<(), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn update_position(
    _handle: &Handle,
    _placement: IconPlacement,
) -> Result<(), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn hide(_handle: &Handle) -> Result<(), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn set_appearance(
    _handle: &Handle,
    _appearance: Appearance,
) -> Result<(), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn set_busy(_handle: &Handle, _busy: bool) -> Result<(), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn set_accent(_handle: &Handle, _accent: crate::Rgb) -> Result<(), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn close(_handle: &Handle) -> Result<(), CaretIconError> {
    Err(CaretIconError::UnsupportedPlatform)
}

pub(crate) fn wake(_handle: &Handle) {}
