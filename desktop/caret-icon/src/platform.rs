#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::{
    close, hide, set_accent, set_appearance, set_busy, show_at, spawn, update_position, wake,
    Handle,
};

#[cfg(not(windows))]
mod other;
#[cfg(not(windows))]
pub(crate) use other::{
    close, hide, set_accent, set_appearance, set_busy, show_at, spawn, update_position, wake,
    Handle,
};
