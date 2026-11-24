#![cfg(windows)]

use std::time::Duration;

use lekhok_caret_icon::{
    Appearance, CaretIcon, CaretIconConfig, Dpi, IconEvent, IconOptions, IconPlacement, Point,
    Rect, VisibilityEligibility,
};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsWindowVisible,
    SendMessageW, GWL_EXSTYLE, GWL_STYLE, WM_LBUTTONUP, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn eligible() -> VisibilityEligibility {
    VisibilityEligibility {
        assistant_enabled: true,
        caret_known: true,
        app_allowed: true,
        sensitive: false,
    }
}

#[test]
#[ignore = "manual Windows UI contract check: creates a real top-level window"]
fn native_window_contract_and_click_channel() {
    let options = IconOptions::default();
    let (icon, events) = CaretIcon::new(CaretIconConfig {
        options,
        appearance: Appearance::Light,
    })
    .unwrap();

    // SAFETY: FindWindowW only reads the window list and the title outlives it.
    let hwnd = unsafe { FindWindowW(std::ptr::null(), wide("Lekhok caret icon").as_ptr()) };
    assert!(!hwnd.is_null(), "native caret icon window was not created");

    // SAFETY: hwnd belongs to this test's icon and remains valid until close.
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        assert_ne!(ex_style & WS_EX_NOACTIVATE, 0);
        assert_ne!(ex_style & WS_EX_TOOLWINDOW, 0);
        assert_ne!(ex_style & WS_EX_TOPMOST, 0);
        assert_ne!(ex_style & WS_EX_LAYERED, 0);
        assert_ne!(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_POPUP, 0);
        assert_eq!(IsWindowVisible(hwnd), 0);
    }

    let placement = IconPlacement {
        anchor: Point::new(500, 400),
        work_area: Rect::new(0, 0, 1920, 1080),
        reserved: Some(Rect::new(500, 380, 100, 40)),
        dpi: Dpi::STANDARD,
        eligibility: eligible(),
    };
    let expected = placement.resolve(options).unwrap().unwrap();

    // SAFETY: GetForegroundWindow has no preconditions.
    let foreground_before = unsafe { GetForegroundWindow() };
    icon.show_at(placement).unwrap();

    // SAFETY: hwnd is still valid and owned by this test.
    unsafe {
        assert_ne!(IsWindowVisible(hwnd), 0);
        assert_eq!(GetForegroundWindow(), foreground_before);

        let mut actual = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert_ne!(GetWindowRect(hwnd, &mut actual), 0);
        assert_eq!(actual.left, expected.x);
        assert_eq!(actual.top, expected.y);
        assert_eq!(actual.right, expected.x + expected.width);
        assert_eq!(actual.bottom, expected.y + expected.height);
    }

    icon.set_appearance(Appearance::Dark).unwrap();

    let moved = IconPlacement {
        anchor: Point::new(700, 500),
        reserved: None,
        ..placement
    };
    let moved_expected = moved.resolve(options).unwrap().unwrap();
    icon.update_position(moved).unwrap();

    // SAFETY: hwnd remains valid until the explicit close below.
    unsafe {
        let mut actual = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert_ne!(GetWindowRect(hwnd, &mut actual), 0);
        assert_eq!(actual.left, moved_expected.x);
        assert_eq!(actual.top, moved_expected.y);
        assert_eq!(GetForegroundWindow(), foreground_before);
    }

    // Deliver the same click message the real window procedure handles. The
    // assertion proves the public event path is the channel, not a callback.
    // SAFETY: hwnd is valid; WM_LBUTTONUP carries harmless client coordinates.
    unsafe {
        SendMessageW(hwnd, WM_LBUTTONUP, 0, (2isize << 16) | 2);
    }
    assert_eq!(
        events.recv_timeout(Duration::from_secs(2)).unwrap(),
        IconEvent::Clicked
    );

    icon.hide().unwrap();
    // SAFETY: the hidden window still exists.
    assert_eq!(unsafe { IsWindowVisible(hwnd) }, 0);
    assert_eq!(unsafe { GetForegroundWindow() }, foreground_before);

    icon.close().unwrap();
    assert!(icon.close().is_ok());
}
