use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Instant;

use windows_sys::Win32::Foundation::{
    GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateEllipticRgn, CreateSolidBrush, DeleteObject, Ellipse, EndPaint, FillRect,
    InvalidateRect, Polygon, SelectObject, SetWindowRgn, UpdateWindow, PAINTSTRUCT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows_sys::Win32::UI::HiDpi::{
    SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW, PostQuitMessage,
    PostThreadMessageW, RegisterClassExW, SetCursor, SetLayeredWindowAttributes, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, UnregisterClassW, CS_HREDRAW,
    CS_VREDRAW, GWLP_USERDATA, HCURSOR, HWND_TOPMOST, IDC_HAND, LWA_COLORKEY, MA_NOACTIVATE, MSG,
    SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, WM_CLOSE, WM_DPICHANGED, WM_ERASEBKGND,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NCDESTROY, WM_NULL, WM_PAINT,
    WM_SETCURSOR, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};

use crate::{
    Appearance, CaretIconConfig, CaretIconError, Dpi, IconEvent, IconEventReceiver, IconOptions,
    IconPlacement, Rect,
};

const WINDOW_TITLE: &str = "Lekhok caret icon";
static NEXT_WINDOW_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

type CommandResult = Result<(), CaretIconError>;

enum Command {
    Show {
        placement: IconPlacement,
        reply: Sender<CommandResult>,
    },
    UpdatePosition {
        placement: IconPlacement,
        reply: Sender<CommandResult>,
    },
    Hide {
        reply: Sender<CommandResult>,
    },
    SetAppearance {
        appearance: Appearance,
        reply: Sender<CommandResult>,
    },
    SetBusy {
        busy: bool,
        reply: Sender<CommandResult>,
    },
    SetAccent {
        accent: crate::Rgb,
        reply: Sender<CommandResult>,
    },
    Close {
        reply: Sender<CommandResult>,
    },
}

pub(crate) struct Handle {
    commands: Sender<Command>,
    thread_id: u32,
    closed: AtomicBool,
}

impl Handle {
    fn request(
        &self,
        make_command: impl FnOnce(Sender<CommandResult>) -> Command,
    ) -> Result<(), CaretIconError> {
        if self.closed.load(Ordering::Acquire) {
            return Err(CaretIconError::WorkerStopped);
        }

        let (reply, receiver) = mpsc::channel();
        if self.commands.send(make_command(reply)).is_err() {
            self.closed.store(true, Ordering::Release);
            return Err(CaretIconError::WorkerStopped);
        }
        self.wake();
        self.receive(receiver)
    }

    fn receive(&self, receiver: Receiver<CommandResult>) -> Result<(), CaretIconError> {
        match receiver.recv_timeout(crate::COMMAND_TIMEOUT) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => {
                self.closed.store(true, Ordering::Release);
                Err(CaretIconError::CommandTimedOut)
            }
            Err(RecvTimeoutError::Disconnected) => {
                self.closed.store(true, Ordering::Release);
                Err(CaretIconError::WorkerStopped)
            }
        }
    }

    fn wake(&self) {
        // SAFETY: posting WM_NULL only wakes this worker's message loop. Failure
        // means the thread already exited, which the reply receiver also detects.
        unsafe {
            PostThreadMessageW(self.thread_id, WM_NULL, 0, 0);
        }
    }
}

pub(crate) fn spawn(
    config: CaretIconConfig,
) -> Result<(Handle, IconEventReceiver), CaretIconError> {
    let initial_size = config.options.physical_diameter(Dpi::STANDARD)?;
    let (command_sender, command_receiver) = mpsc::channel();
    let (event_sender, event_receiver) = mpsc::channel();
    let (ready_sender, ready_receiver) = mpsc::channel();

    thread::Builder::new()
        .name("lekhok-caret-icon".to_owned())
        .spawn(move || {
            let thread_id = unsafe { GetCurrentThreadId() };
            let setup = worker_setup(config, initial_size);
            match setup {
                Err(error) => {
                    let _ = ready_sender.send(Err(error));
                }
                Ok(window) => {
                    if ready_sender.send(Ok(thread_id)).is_err() {
                        return;
                    }
                    window.run(command_receiver, event_sender);
                }
            }
        })
        .map_err(CaretIconError::ThreadSpawn)?;

    let thread_id = ready_receiver
        .recv()
        .map_err(|_| CaretIconError::WorkerStopped)??;

    Ok((
        Handle {
            commands: command_sender,
            thread_id,
            closed: AtomicBool::new(false),
        },
        event_receiver,
    ))
}

fn worker_setup(
    config: CaretIconConfig,
    initial_size: u32,
) -> Result<NativeWindow, CaretIconError> {
    // Per-monitor awareness keeps the physical-pixel placement contract from
    // being virtualized by Windows. This changes only the worker thread.
    // SAFETY: the constant is a documented system DPI-awareness context.
    if unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }.is_null()
    {
        return Err(last_error("SetThreadDpiAwarenessContext"));
    }

    NativeWindow::create(initial_size, config.options, config.appearance)
}

pub(crate) fn show_at(handle: &Handle, placement: IconPlacement) -> Result<(), CaretIconError> {
    handle.request(|reply| Command::Show { placement, reply })
}

pub(crate) fn update_position(
    handle: &Handle,
    placement: IconPlacement,
) -> Result<(), CaretIconError> {
    handle.request(|reply| Command::UpdatePosition { placement, reply })
}

pub(crate) fn hide(handle: &Handle) -> Result<(), CaretIconError> {
    handle.request(|reply| Command::Hide { reply })
}

pub(crate) fn set_appearance(
    handle: &Handle,
    appearance: Appearance,
) -> Result<(), CaretIconError> {
    handle.request(|reply| Command::SetAppearance { appearance, reply })
}

pub(crate) fn set_busy(handle: &Handle, busy: bool) -> Result<(), CaretIconError> {
    handle.request(|reply| Command::SetBusy { busy, reply })
}

pub(crate) fn set_accent(handle: &Handle, accent: crate::Rgb) -> Result<(), CaretIconError> {
    handle.request(|reply| Command::SetAccent { accent, reply })
}

pub(crate) fn close(handle: &Handle) -> Result<(), CaretIconError> {
    if handle.closed.swap(true, Ordering::AcqRel) {
        return Ok(());
    }

    let (reply, receiver) = mpsc::channel();
    if handle.commands.send(Command::Close { reply }).is_err() {
        return Err(CaretIconError::WorkerStopped);
    }
    handle.wake();
    handle.receive(receiver)
}

pub(crate) fn wake(handle: &Handle) {
    handle.wake();
}

struct WindowState {
    events: Sender<IconEvent>,
    options: IconOptions,
    appearance: Cell<Appearance>,
    accent: Cell<Option<crate::Rgb>>,
    busy: Cell<bool>,
    /// 0.0 = sparkle, 1.0 = busy dots. Moves smoothly over TRANSITION_MS.
    presence: Cell<f32>,
    /// First frame on which the busy dots became visible in the current show
    /// cycle. Used to hold a minimum dwell so rapid cancellations do not flash.
    first_visible_at: Cell<Option<Instant>>,
    busy_phase: Cell<u32>,
    timer_on: Cell<bool>,
    timer_interval_ms: Cell<u32>,
    last_tick: Cell<Option<Instant>>,
    cursor: HCURSOR,
    wants_visible: Cell<bool>,
    visible: Cell<bool>,
    last_placement: Cell<Option<IconPlacement>>,
    dragging: Cell<bool>,
    drag_start: Cell<(i32, i32)>,
    window_start: Cell<(i32, i32)>,
    drag_moved: Cell<bool>,
    user_moved: Cell<bool>,
    moved_position: Cell<(i32, i32)>,
    last_bounds: Cell<Option<Rect>>,
}

/// Pointer movement in pixels below this is treated as a click jitter, not a
/// deliberate drag of the caret icon.
const DRAG_THRESHOLD_PX: i32 = 8;
/// Native busy animation: three dots breathe and bounce in a loop while a
/// model call or action runs. 90 ms is smooth at 28 px without waking the UI
/// more than about eleven times a second.
const BUSY_TIMER_ID: usize = 1;
const BUSY_FRAME_MS: u32 = 90;
const BUSY_PHASE_PERIOD: u32 = 8;
/// Smooth sparkle <-> busy-dots morph. 20 ms ticks are used only during the
/// 100 ms transition and minimum dwell; steady animation stays at 90 ms.
const TRANSITION_FRAME_MS: u32 = 20;
const TRANSITION_MS: f32 = 100.0;
/// Once busy dots are visible they stay at least this long and consecutive
/// requests keep the dots continuous instead of flickering off and on.
const MIN_BUSY_DWELL_MS: u64 = 180;

// The phase tables are pure so the animation can be tested without a window.
const BUSY_LIFT: [i32; BUSY_PHASE_PERIOD as usize] = [0, 2, 3, 2, 0, -1, -2, -1];
const BUSY_SIZE: [u32; BUSY_PHASE_PERIOD as usize] = [80, 95, 115, 130, 115, 95, 80, 70];

fn busy_dot_frame(phase: u32, index: usize) -> (i32, u32) {
    let cycle = (phase + index as u32 * 2) % BUSY_PHASE_PERIOD;
    (BUSY_LIFT[cycle as usize], BUSY_SIZE[cycle as usize])
}

/// Move the visual presence toward the target by elapsed real time. Pure so
/// the 100 ms cross-fade and its cancellation symmetry are unit-testable.
fn transition_presence(presence: f32, target_busy: bool, elapsed_ms: u32) -> f32 {
    let step = elapsed_ms as f32 / TRANSITION_MS;
    if target_busy {
        (presence + step).clamp(0.0, 1.0)
    } else {
        (presence - step).clamp(0.0, 1.0)
    }
}

fn busy_dwell_active(first_visible_at: Option<Instant>, now: Instant) -> bool {
    first_visible_at.is_some_and(|started| {
        now.saturating_duration_since(started).as_millis() < u128::from(MIN_BUSY_DWELL_MS)
    })
}

fn desired_timer_interval(state: &WindowState, now: Instant) -> Option<u32> {
    if !state.visible.get() {
        return None;
    }
    let busy = state.busy.get();
    let presence = state.presence.get();
    let within_dwell = presence > 0.0 && busy_dwell_active(state.first_visible_at.get(), now);
    // Even after the logical request ends, keep ramping/holding the dots until
    // the minimum dwell expires. A new request during that window simply keeps
    // the same presence and makes the motion continuous.
    let visual_target = busy || (presence > 0.0 && within_dwell);
    let target = if visual_target { 1.0 } else { 0.0 };
    if (presence - target).abs() > f32::EPSILON {
        return Some(TRANSITION_FRAME_MS);
    }
    if within_dwell {
        return Some(TRANSITION_FRAME_MS);
    }
    if visual_target {
        return Some(BUSY_FRAME_MS);
    }
    None
}

fn stop_timer_for_window(hwnd: HWND, state: &WindowState) {
    if state.timer_on.get() {
        // SAFETY: kills only the timer id installed on this worker window.
        unsafe {
            KillTimer(hwnd, BUSY_TIMER_ID);
        }
    }
    state.timer_on.set(false);
    state.timer_interval_ms.set(0);
}

fn sync_timer_for_window(hwnd: HWND, state: &WindowState) {
    let now = Instant::now();
    match desired_timer_interval(state, now) {
        Some(interval_ms) => {
            if state.timer_on.get() && state.timer_interval_ms.get() == interval_ms {
                return;
            }
            if state.timer_on.get() {
                // SAFETY: replaces only this worker's timer.
                unsafe {
                    KillTimer(hwnd, BUSY_TIMER_ID);
                }
            }
            // SAFETY: the window handle is owned by this worker and the id is
            // unique within it. A null callback posts WM_TIMER to this window.
            let started = unsafe { SetTimer(hwnd, BUSY_TIMER_ID, interval_ms, None) };
            state.timer_on.set(started != 0);
            state
                .timer_interval_ms
                .set(if started != 0 { interval_ms } else { 0 });
            if started != 0 {
                state.last_tick.set(Some(now));
            }
        }
        None => stop_timer_for_window(hwnd, state),
    }
}

fn drag_exceeded_threshold(dx: i32, dy: i32) -> bool {
    dx.abs() > DRAG_THRESHOLD_PX || dy.abs() > DRAG_THRESHOLD_PX
}

struct NativeWindow {
    hwnd: HWND,
    instance: HINSTANCE,
    class_name: Vec<u16>,
    options: IconOptions,
    appearance: Appearance,
}

impl NativeWindow {
    fn create(
        initial_size: u32,
        options: IconOptions,
        appearance: Appearance,
    ) -> Result<Self, CaretIconError> {
        // SAFETY: GetModuleHandleW with a null name returns this executable's
        // module handle, which is valid for class and window creation.
        let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
        if instance.is_null() {
            return Err(last_error("GetModuleHandleW"));
        }

        let process_id = unsafe { GetCurrentProcessId() };
        let window_id = NEXT_WINDOW_ID.fetch_add(1, Ordering::Relaxed);
        let class_name = to_wide(&format!("Lekhok.CaretIcon.{process_id}.{window_id}"));
        let title = to_wide(WINDOW_TITLE);
        let cursor = unsafe { LoadCursorW(instance, IDC_HAND) };

        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: std::ptr::null_mut(),
            hCursor: cursor,
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };

        // SAFETY: all pointers in `class` remain valid through this call.
        if unsafe { RegisterClassExW(&class) } == 0 {
            return Err(last_error("RegisterClassExW"));
        }

        // SAFETY: the class was registered above. The window starts hidden;
        // NOACTIVATE, TOOLWINDOW, TOPMOST, and LAYERED are the required shell
        // contract. No owner is assigned, and TOOLWINDOW excludes the taskbar.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                initial_size as i32,
                initial_size as i32,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            )
        };

        if hwnd.is_null() {
            let error = last_error("CreateWindowExW");
            // SAFETY: no window uses this uniquely named class.
            unsafe {
                UnregisterClassW(class_name.as_ptr(), instance);
            }
            return Err(error);
        }

        let window = Self {
            hwnd,
            instance,
            class_name,
            options,
            appearance,
        };

        // Black is the colour key. Painting fills the square black and then
        // draws one solid-colour ellipse, leaving only the circular icon visible.
        // SAFETY: the window exists and has WS_EX_LAYERED.
        if unsafe { SetLayeredWindowAttributes(window.hwnd, 0, 255, LWA_COLORKEY) } == 0 {
            let error = last_error("SetLayeredWindowAttributes");
            // SAFETY: construction failed after the window was created. Destroy
            // it and unregister the uniquely named class before returning.
            unsafe {
                DestroyWindow(window.hwnd);
                UnregisterClassW(window.class_name.as_ptr(), window.instance);
            }
            return Err(error);
        }

        // Keep construction parameters on the worker; WindowState receives
        // copies below before any public command can execute.
        Ok(window)
    }

    fn run(mut self, commands: Receiver<Command>, events: Sender<IconEvent>) {
        // SAFETY: IDC_HAND is a shared system cursor resource.
        let cursor = unsafe { LoadCursorW(self.instance, IDC_HAND) };
        let state = WindowState {
            events,
            options: self.options,
            appearance: Cell::new(self.appearance),
            accent: Cell::new(None),
            busy: Cell::new(false),
            presence: Cell::new(0.0),
            first_visible_at: Cell::new(None),
            busy_phase: Cell::new(0),
            timer_on: Cell::new(false),
            timer_interval_ms: Cell::new(0),
            last_tick: Cell::new(None),
            cursor,
            wants_visible: Cell::new(false),
            visible: Cell::new(false),
            last_placement: Cell::new(None),
            dragging: Cell::new(false),
            drag_start: Cell::new((0, 0)),
            window_start: Cell::new((0, 0)),
            drag_moved: Cell::new(false),
            user_moved: Cell::new(false),
            moved_position: Cell::new((0, 0)),
            last_bounds: Cell::new(None),
        };

        // SAFETY: `state` lives on this worker stack until after the message loop
        // exits. The pointer is cleared before the stack value is dropped.
        let state_ptr = &state as *const WindowState;
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, state_ptr as isize);
        }

        self.message_loop(&state, &commands);

        if !self.hwnd.is_null() {
            // SAFETY: clearing user data prevents WM_NCDESTROY or any final
            // message from observing the stack value after `run` returns.
            unsafe {
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            }
        }
    }

    fn message_loop(&mut self, state: &WindowState, commands: &Receiver<Command>) {
        loop {
            let mut message: MSG = unsafe { std::mem::zeroed() };
            let result = unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };
            if result == 0 || result == -1 {
                return;
            }

            // SAFETY: `message` is initialized by GetMessageW.
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }

            loop {
                let command = match commands.try_recv() {
                    Ok(command) => command,
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => return,
                };
                if !self.handle_command(command, state) {
                    return;
                }
            }
        }
    }

    fn handle_command(&mut self, command: Command, state: &WindowState) -> bool {
        match command {
            Command::Show { placement, reply } => {
                if let Some(previous) = state.last_placement.get() {
                    if previous.anchor != placement.anchor {
                        state.user_moved.set(false);
                    }
                }
                state.wants_visible.set(true);
                state.last_placement.set(Some(placement));
                let _ = reply.send(self.refresh_placement(state));
            }
            Command::UpdatePosition { placement, reply } => {
                if let Some(previous) = state.last_placement.get() {
                    if previous.anchor != placement.anchor {
                        state.user_moved.set(false);
                    }
                }
                state.last_placement.set(Some(placement));
                let _ = reply.send(self.refresh_placement(state));
            }
            Command::Hide { reply } => {
                state.wants_visible.set(false);
                let _ = reply.send(self.hide_window(state));
            }
            Command::SetAppearance { appearance, reply } => {
                state.appearance.set(appearance);
                if state.visible.get() {
                    // SAFETY: invalidation only requests a paint on our window.
                    unsafe {
                        InvalidateRect(self.hwnd, std::ptr::null(), 0);
                        UpdateWindow(self.hwnd);
                    }
                }
                let _ = reply.send(Ok(()));
            }
            Command::SetBusy { busy, reply } => {
                state.busy.set(busy);
                if busy && state.presence.get() <= 0.0 {
                    state.busy_phase.set(0);
                }
                self.sync_busy_timer(state);
                if state.visible.get() {
                    // SAFETY: invalidation only requests a paint on our window.
                    unsafe {
                        InvalidateRect(self.hwnd, std::ptr::null(), 0);
                        UpdateWindow(self.hwnd);
                    }
                }
                let _ = reply.send(Ok(()));
            }
            Command::SetAccent { accent, reply } => {
                state.accent.set(Some(accent));
                if state.visible.get() {
                    // SAFETY: invalidation only requests a paint on our window.
                    unsafe {
                        InvalidateRect(self.hwnd, std::ptr::null(), 0);
                        UpdateWindow(self.hwnd);
                    }
                }
                let _ = reply.send(Ok(()));
            }
            Command::Close { reply } => {
                state.visible.set(false);
                self.stop_busy_timer(state);
                let result = self.destroy_window();
                let _ = reply.send(result);
                // SAFETY: WM_QUIT ends this worker's GetMessageW loop.
                unsafe {
                    PostQuitMessage(0);
                }
                return false;
            }
        }
        true
    }

    fn stop_busy_timer(&self, state: &WindowState) {
        stop_timer_for_window(self.hwnd, state);
    }

    fn sync_busy_timer(&self, state: &WindowState) {
        sync_timer_for_window(self.hwnd, state);
    }

    fn refresh_placement(&mut self, state: &WindowState) -> Result<(), CaretIconError> {
        if state.dragging.get() {
            // The user is moving the icon; do not fight them with auto-placement.
            return Ok(());
        }
        if state.user_moved.get() {
            // Keep the icon where the user dropped it until the caret moves.
            let (x, y) = state.moved_position.get();
            let _ = unsafe {
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_SHOWWINDOW,
                )
            };
            return Ok(());
        }
        if !state.wants_visible.get() {
            return self.hide_window(state);
        }

        let placement = state
            .last_placement
            .get()
            .ok_or(CaretIconError::WorkerStopped)?;
        match placement.resolve(state.options) {
            Ok(Some(bounds)) => self.position_window(bounds, state),
            Ok(None) => self.hide_window(state),
            Err(error) => {
                let _ = self.hide_window(state);
                Err(error.into())
            }
        }
    }

    fn position_window(&mut self, bounds: Rect, state: &WindowState) -> Result<(), CaretIconError> {
        // Skip redundant Win32 calls while the resolved bounds are unchanged;
        // the UIA caret rect can jitter by a pixel between polls.
        if state.visible.get() && state.last_bounds.get() == Some(bounds) {
            return Ok(());
        }
        // SAFETY: all coordinates came from the clamped physical-pixel geometry.
        if unsafe {
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                bounds.x,
                bounds.y,
                bounds.width,
                bounds.height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        } == 0
        {
            let error = last_error("SetWindowPos");
            let _ = self.hide_window(state);
            return Err(error);
        }
        state.visible.set(true);
        state.last_bounds.set(Some(bounds));
        self.sync_busy_timer(state);
        set_circular_region(self.hwnd, bounds.width, bounds.height)
    }

    fn hide_window(&mut self, state: &WindowState) -> Result<(), CaretIconError> {
        if !state.visible.get() {
            self.stop_busy_timer(state);
            return Ok(());
        }

        self.stop_busy_timer(state);
        // SAFETY: hides only this worker's window.
        let result = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        state.visible.set(false);
        state.last_bounds.set(None);
        // Next show starts cleanly from the sparkle; if busy was requested
        // while hidden the fade-in starts from 0 on first paint.
        state.presence.set(0.0);
        state.first_visible_at.set(None);
        state.last_tick.set(None);
        if result == 0 {
            Err(last_error("ShowWindow"))
        } else {
            Ok(())
        }
    }

    fn destroy_window(&mut self) -> Result<(), CaretIconError> {
        if self.hwnd.is_null() {
            return Ok(());
        }

        // SAFETY: destroys only the window created by this worker.
        let result = unsafe { DestroyWindow(self.hwnd) };
        self.hwnd = std::ptr::null_mut();
        if result == 0 {
            Err(last_error("DestroyWindow"))
        } else {
            Ok(())
        }
    }
}

impl Drop for NativeWindow {
    fn drop(&mut self) {
        if !self.hwnd.is_null() {
            // SAFETY: this is the window created by this worker. User data has
            // already been cleared by `run`; constructor failures never set it.
            unsafe {
                DestroyWindow(self.hwnd);
            }
            self.hwnd = std::ptr::null_mut();
        }

        // SAFETY: the uniquely named class has no remaining windows.
        unsafe {
            UnregisterClassW(self.class_name.as_ptr(), self.instance);
        }
    }
}

// SAFETY: this is the private procedure for the window class registered above.
// It never unwraps a host callback and only sends a channel event on click.
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const WindowState;

    if message == WM_NCDESTROY {
        if !state_ptr.is_null() {
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
        }
        return 0;
    }

    let state = if state_ptr.is_null() {
        None
    } else {
        Some(&*state_ptr)
    };

    match message {
        WM_ERASEBKGND => 1,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_PAINT => {
            if let Some(state) = state {
                paint_icon(
                    hwnd,
                    state.presence.get(),
                    state.busy_phase.get(),
                    state.accent.get().unwrap_or(state.appearance.get().color()),
                );
            }
            0
        }
        WM_TIMER => {
            if wparam == BUSY_TIMER_ID {
                if let Some(state) = state {
                    if state.visible.get() {
                        let now = Instant::now();
                        let elapsed_ms = state
                            .last_tick
                            .get()
                            .map(|previous| {
                                now.saturating_duration_since(previous)
                                    .as_millis()
                                    .min(u128::from(u32::MAX))
                                    as u32
                            })
                            .unwrap_or(0);
                        state.last_tick.set(Some(now));
                        let mut presence = state.presence.get();
                        let busy = state.busy.get();
                        let within_dwell =
                            presence > 0.0 && busy_dwell_active(state.first_visible_at.get(), now);
                        // During the minimum dwell, a cancelled request keeps
                        // the dots ramping to full until the dwell expires; a
                        // new request in that window keeps them continuous.
                        let visual_target = busy || (presence > 0.0 && within_dwell);
                        presence = transition_presence(presence, visual_target, elapsed_ms);
                        if presence > 0.0 && state.first_visible_at.get().is_none() {
                            state.first_visible_at.set(Some(now));
                        }
                        if presence <= 0.0 {
                            presence = 0.0;
                            state.first_visible_at.set(None);
                        }
                        state.presence.set(presence);
                        if presence > 0.0 {
                            state.busy_phase.set(state.busy_phase.get().wrapping_add(1));
                        }
                        sync_timer_for_window(hwnd, state);
                        // SAFETY: invalidation only requests a paint on our window.
                        unsafe {
                            InvalidateRect(hwnd, std::ptr::null(), 0);
                        }
                    } else {
                        stop_timer_for_window(hwnd, state);
                    }
                }
                return 0;
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_SETCURSOR => {
            if let Some(state) = state {
                if !state.cursor.is_null() {
                    unsafe {
                        SetCursor(state.cursor);
                    }
                }
            }
            1
        }
        WM_LBUTTONDOWN => {
            if let Some(state) = state {
                state.dragging.set(true);
                state.drag_moved.set(false);
                let mut cursor =
                    unsafe { std::mem::zeroed::<windows_sys::Win32::Foundation::POINT>() };
                let _ = unsafe { GetCursorPos(&mut cursor) };
                state.drag_start.set((cursor.x, cursor.y));
                let mut rect =
                    unsafe { std::mem::zeroed::<windows_sys::Win32::Foundation::RECT>() };
                let _ = unsafe { GetWindowRect(hwnd, &mut rect) };
                state.window_start.set((rect.left, rect.top));
            }
            unsafe {
                SetCapture(hwnd);
            }
            0
        }
        WM_MOUSEMOVE => {
            if let Some(state) = state {
                if state.dragging.get() {
                    let mut cursor =
                        unsafe { std::mem::zeroed::<windows_sys::Win32::Foundation::POINT>() };
                    let _ = unsafe { GetCursorPos(&mut cursor) };
                    let (sx, sy) = state.drag_start.get();
                    let (wx, wy) = state.window_start.get();
                    let dx = cursor.x - sx;
                    let dy = cursor.y - sy;
                    // A click often moves the pointer a few pixels. Only a
                    // deliberate drag should suppress the click event and move
                    // the icon away from the caret.
                    if drag_exceeded_threshold(dx, dy) {
                        state.drag_moved.set(true);
                    }
                    let _ = unsafe {
                        SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            wx + dx,
                            wy + dy,
                            0,
                            0,
                            SWP_NOACTIVATE | SWP_NOSIZE | SWP_SHOWWINDOW,
                        )
                    };
                }
            }
            0
        }
        WM_LBUTTONUP => {
            unsafe {
                ReleaseCapture();
            }
            if let Some(state) = state {
                let was_drag = state.drag_moved.get();
                state.dragging.set(false);
                state.drag_moved.set(false);
                if was_drag {
                    let mut rect =
                        unsafe { std::mem::zeroed::<windows_sys::Win32::Foundation::RECT>() };
                    let _ = unsafe { GetWindowRect(hwnd, &mut rect) };
                    state.moved_position.set((rect.left, rect.top));
                    state.user_moved.set(true);
                } else {
                    let _ = state.events.send(IconEvent::Clicked);
                }
            }
            0
        }
        WM_DPICHANGED => {
            if let Some(state) = state {
                if state.wants_visible.get() {
                    if let Some(mut placement) = state.last_placement.get() {
                        if let Ok(dpi) = Dpi::new((wparam & 0xffff) as u32) {
                            placement.dpi = dpi;
                            match placement.resolve(state.options) {
                                Ok(Some(bounds)) => {
                                    if position_topmost(hwnd, bounds).is_err() {
                                        hide_topmost(hwnd);
                                        state.visible.set(false);
                                    }
                                }
                                Ok(None) | Err(_) => {
                                    hide_topmost(hwnd);
                                    state.visible.set(false);
                                }
                            }
                        }
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            unsafe {
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn position_topmost(hwnd: HWND, bounds: Rect) -> Result<(), CaretIconError> {
    // SAFETY: bounds were produced by the pure clamped placement rule.
    if unsafe {
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )
    } == 0
    {
        Err(last_error("SetWindowPos"))
    } else {
        set_circular_region(hwnd, bounds.width, bounds.height)
    }
}

fn set_circular_region(hwnd: HWND, width: i32, height: i32) -> Result<(), CaretIconError> {
    // SAFETY: width and height are positive physical dimensions produced by the
    // clamped placement rule. The region is owned by Windows after success.
    let region = unsafe { CreateEllipticRgn(0, 0, width, height) };
    if region.is_null() {
        return Err(last_error("CreateEllipticRgn"));
    }
    let previous = unsafe { SetWindowRgn(hwnd, region, 1) };
    if previous == 0 {
        // SAFETY: SetWindowRgn did not take ownership, so the caller must free it.
        unsafe {
            DeleteObject(region);
        }
        return Err(last_error("SetWindowRgn"));
    }
    Ok(())
}

fn hide_topmost(hwnd: HWND) {
    // SAFETY: hides only this window; failure is intentionally ignored in the
    // DPI-change path because the host will send a fresh placement.
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
}

fn paint_icon(hwnd: HWND, presence: f32, busy_phase: u32, accent_color: crate::Rgb) {
    let mut paint = unsafe { std::mem::zeroed::<PAINTSTRUCT>() };
    // SAFETY: BeginPaint/EndPaint are paired for WM_PAINT on a valid window.
    let hdc = unsafe { BeginPaint(hwnd, &mut paint) };
    if hdc.is_null() {
        return;
    }

    let mut client = unsafe { std::mem::zeroed::<windows_sys::Win32::Foundation::RECT>() };
    if unsafe { GetClientRect(hwnd, &mut client) } != 0 && client.right > 0 && client.bottom > 0 {
        // A deep-navy badge with a two-pixel accent ring reads as a button at
        // 28 px, on both light and dark editors, without a bitmap or GDI+.
        let background = unsafe { CreateSolidBrush(0) };
        let edge = unsafe { CreateSolidBrush(crate::Rgb::new(2, 6, 23).to_colorref()) };
        let accent = unsafe { CreateSolidBrush(accent_color.to_colorref()) };
        let inner = unsafe { CreateSolidBrush(crate::Rgb::new(15, 23, 42).to_colorref()) };
        let presence = presence.clamp(0.0, 1.0);
        // Cross-fade mark colours into the navy inner disc during the short
        // morph so sparkle -> dots never hard-flashes.
        let blended = |alpha: f32| {
            let mix = |base: u8| -> u8 {
                (f32::from(base) + (255.0 - f32::from(base)) * alpha)
                    .round()
                    .clamp(0.0, 255.0) as u8
            };
            crate::Rgb::new(mix(15), mix(23), mix(42))
        };
        let sparkle_mark =
            unsafe { CreateSolidBrush(blended((1.0 - presence).clamp(0.0, 1.0)).to_colorref()) };
        let dots_mark =
            unsafe { CreateSolidBrush(blended(presence.clamp(0.0, 1.0)).to_colorref()) };
        if !background.is_null()
            && !edge.is_null()
            && !accent.is_null()
            && !inner.is_null()
            && !sparkle_mark.is_null()
            && !dots_mark.is_null()
        {
            unsafe {
                FillRect(hdc, &client, background);
                let previous = SelectObject(hdc, edge);
                Ellipse(hdc, 0, 0, client.right, client.bottom);
                SelectObject(hdc, accent);
                Ellipse(hdc, 1, 1, client.right - 1, client.bottom - 1);
                SelectObject(hdc, inner);
                Ellipse(hdc, 3, 3, client.right - 3, client.bottom - 3);
                if !previous.is_null() {
                    SelectObject(hdc, previous);
                }

                let width = client.right - client.left;
                let height = client.bottom - client.top;
                let size = width.min(height) as f32;
                let cx = (width - 1) / 2;
                let cy = (height - 1) / 2;
                if presence < 0.995 {
                    // A crisp four-point sparkle plus a small companion star:
                    // the assistant mark, not a generic gear. It stays crisp at
                    // presence 0 and gently contracts while morphing out.
                    let old_brush = SelectObject(hdc, sparkle_mark);
                    let sparkle_scale = 1.0 - presence * 0.25;
                    let sparkle = |center_x: i32, center_y: i32, outer: i32, inner: i32| {
                        let points = [
                            POINT {
                                x: center_x,
                                y: center_y - outer,
                            },
                            POINT {
                                x: center_x + inner,
                                y: center_y - inner,
                            },
                            POINT {
                                x: center_x + outer,
                                y: center_y,
                            },
                            POINT {
                                x: center_x + inner,
                                y: center_y + inner,
                            },
                            POINT {
                                x: center_x,
                                y: center_y + outer,
                            },
                            POINT {
                                x: center_x - inner,
                                y: center_y + inner,
                            },
                            POINT {
                                x: center_x - outer,
                                y: center_y,
                            },
                            POINT {
                                x: center_x - inner,
                                y: center_y - inner,
                            },
                        ];
                        Polygon(hdc, points.as_ptr(), points.len() as i32);
                    };
                    let outer = (((size * 0.34).max(4.0)) * sparkle_scale).max(1.0) as i32;
                    let inner = ((outer as f32) * 0.28).max(1.0) as i32;
                    sparkle(cx, cy, outer, inner);
                    let small_outer = (((size * 0.12).max(2.0)) * sparkle_scale).max(1.0) as i32;
                    let small_inner = ((small_outer as f32) * 0.32).max(1.0) as i32;
                    let offset = (size * 0.24) as i32;
                    sparkle(cx + offset, cy - offset, small_outer, small_inner);
                    if !old_brush.is_null() {
                        SelectObject(hdc, old_brush);
                    }
                }
                if presence > 0.005 {
                    // Three bouncing dots: the model is working. The worker
                    // invalidates on a 90 ms timer while visible and busy (and
                    // a 20 ms timer during the short morph/dwell), so both
                    // automatic ghosts/proofread and explicit actions animate
                    // without activating the icon or cancelling input.
                    let old_brush = SelectObject(hdc, dots_mark);
                    let dot_scale = 0.55 + 0.45 * presence;
                    let base_radius = (size * 0.075).max(1.5) * dot_scale;
                    let gap = (size * 0.18).max(4.0) as i32;
                    let lift_unit = (size / 28.0).max(1.0) * dot_scale;
                    for (index, offset) in [-gap, 0, gap].into_iter().enumerate() {
                        let (lift, size_percent) = busy_dot_frame(busy_phase, index);
                        let radius = (base_radius * size_percent as f32 / 100.0) as i32;
                        let radius = radius.max(1);
                        let dy = (lift as f32 * lift_unit).round() as i32;
                        Ellipse(
                            hdc,
                            cx + offset - radius,
                            cy + dy - radius,
                            cx + offset + radius + 1,
                            cy + dy + radius + 1,
                        );
                    }
                    if !old_brush.is_null() {
                        SelectObject(hdc, old_brush);
                    }
                }
            }
        }
        for brush in [background, edge, accent, inner, sparkle_mark, dots_mark] {
            if !brush.is_null() {
                unsafe {
                    DeleteObject(brush);
                }
            }
        }
    }

    unsafe {
        EndPaint(hwnd, &paint);
    }
}

fn last_error(operation: &'static str) -> CaretIconError {
    // SAFETY: GetLastError has no preconditions. Callers invoke it immediately
    // after the failed Windows API operation.
    CaretIconError::Windows {
        operation,
        code: unsafe { GetLastError() },
    }
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::{
        busy_dot_frame, busy_dwell_active, drag_exceeded_threshold, transition_presence,
        BUSY_PHASE_PERIOD, MIN_BUSY_DWELL_MS, TRANSITION_MS,
    };
    use std::time::{Duration, Instant};

    #[test]
    fn click_jitter_does_not_start_a_drag() {
        assert!(!drag_exceeded_threshold(0, 0));
        assert!(!drag_exceeded_threshold(3, -4));
        assert!(!drag_exceeded_threshold(8, 8));
        assert!(drag_exceeded_threshold(9, 0));
        assert!(drag_exceeded_threshold(0, -9));
        assert!(drag_exceeded_threshold(-12, 2));
    }

    #[test]
    fn busy_dots_animate_and_repeat_every_period() {
        // Each painted frame changes at least one dot's lift or size; the
        // frames wrap cleanly after the period so no timer phase can stall.
        let frame = |phase: u32| {
            [
                busy_dot_frame(phase, 0),
                busy_dot_frame(phase, 1),
                busy_dot_frame(phase, 2),
            ]
        };
        assert_eq!(frame(0), frame(BUSY_PHASE_PERIOD));
        assert_ne!(frame(0), frame(1));
        assert_ne!(frame(1), frame(2));
        assert_ne!(frame(2), frame(3));
        // Index phases are offset so the three dots are not synchronized.
        assert_ne!(busy_dot_frame(0, 0), busy_dot_frame(0, 1));
        assert_ne!(busy_dot_frame(0, 1), busy_dot_frame(0, 2));
    }

    #[test]
    fn busy_presence_morphs_smoothly_in_both_directions() {
        // 80-120 ms cross-fade, symmetric on start and cancel.
        assert!((80.0..=120.0).contains(&TRANSITION_MS));
        let halfway = transition_presence(0.0, true, (TRANSITION_MS / 2.0) as u32);
        assert!((halfway - 0.5).abs() < 0.01, "halfway={halfway}");
        assert_eq!(transition_presence(0.0, true, 250), 1.0);
        let fading = transition_presence(1.0, false, 20);
        assert!(fading > 0.0 && fading < 1.0);
        assert_eq!(transition_presence(fading, false, 250), 0.0);
        // Clamps stay within [0, 1] for any elapsed time.
        assert_eq!(transition_presence(1.0, true, 1000), 1.0);
        assert_eq!(transition_presence(0.0, false, 1000), 0.0);
    }

    #[test]
    fn busy_dots_hold_a_minimum_dwell_to_avoid_flicker() {
        assert!((150..=250).contains(&MIN_BUSY_DWELL_MS));
        let now = Instant::now();
        let started = now - Duration::from_millis(MIN_BUSY_DWELL_MS - 20);
        assert!(busy_dwell_active(Some(started), now));
        let old = now - Duration::from_millis(MIN_BUSY_DWELL_MS + 1);
        assert!(!busy_dwell_active(Some(old), now));
        assert!(!busy_dwell_active(None, now));
    }
}
