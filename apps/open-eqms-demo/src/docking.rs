//! Docking: when a program is started from Open-EQMS, the window of the program and the window
//! of Open-EQMS are placed side by side on the screen, so that the documentation and the
//! drawing (or the spreadsheet) are open together. The program is not built in or embedded: it
//! keeps its own window, and only its place and size on the screen are set.
//!
//! This works on Windows. On other systems the windows are left where the system puts them (a
//! window manager of Linux or macOS does not let a program place the windows of another).

/// A rectangle of the screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

/// The share of the screen width that Open-EQMS keeps on the left; the program has the rest.
pub const LEFT_PERCENT: i32 = 45;

/// The area split in two: this window on the left, the program on the right.
pub fn split(area: Rect) -> (Rect, Rect) {
    let edge = area.left + area.width() * LEFT_PERCENT / 100;
    (
        Rect {
            right: edge,
            ..area
        },
        Rect { left: edge, ..area },
    )
}

/// What is known of the windows before a program is started: the windows that are there then
/// are not the program's.
#[derive(Clone, Debug, Default)]
pub struct Before(Vec<isize>);

/// The windows now, to be taken just before a program is started.
pub fn before() -> Before {
    Before(system::visible_windows())
}

/// Waits (in the background, the caller does not wait) for the window the program opens, then
/// places it on the right and the window of Open-EQMS on the left.
pub fn dock_when_shown(before: Before) {
    if !cfg!(windows) {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("docking".to_owned())
        .spawn(move || system::dock(&before.0));
}

/// True when this system can place the windows.
pub const fn supported() -> bool {
    cfg!(windows)
}

#[cfg(windows)]
mod system {
    use super::{split, Rect};
    use std::ffi::c_void;
    use std::time::{Duration, Instant};

    type Hwnd = isize;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rc {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(callback: extern "system" fn(Hwnd, isize) -> i32, param: isize) -> i32;
        fn IsWindowVisible(window: Hwnd) -> i32;
        fn IsZoomed(window: Hwnd) -> i32;
        fn GetWindowTextLengthW(window: Hwnd) -> i32;
        fn GetWindowThreadProcessId(window: Hwnd, process: *mut u32) -> u32;
        fn GetWindow(window: Hwnd, command: u32) -> Hwnd;
        fn GetWindowLongW(window: Hwnd, index: i32) -> i32;
        fn GetWindowRect(window: Hwnd, rect: *mut Rc) -> i32;
        fn MoveWindow(window: Hwnd, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
        fn ShowWindow(window: Hwnd, command: i32) -> i32;
        fn SystemParametersInfoW(action: u32, param: u32, value: *mut c_void, ini: u32) -> i32;
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmGetWindowAttribute(
            window: Hwnd,
            attribute: u32,
            value: *mut c_void,
            size: u32,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
    }

    const GW_OWNER: u32 = 4;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: i32 = 0x80;
    const SW_RESTORE: i32 = 9;
    const SPI_GETWORKAREA: u32 = 0x30;
    const DWMWA_CLOAKED: u32 = 14;

    extern "system" fn collect(window: Hwnd, list: isize) -> i32 {
        // SAFETY: `list` is the address of the Vec that `all_windows` passes and keeps alive
        // for the whole call of EnumWindows.
        let list = unsafe { &mut *(list as *mut Vec<Hwnd>) };
        list.push(window);
        1
    }

    fn all_windows() -> Vec<Hwnd> {
        let mut list: Vec<Hwnd> = Vec::new();
        // SAFETY: the callback only pushes onto `list`, which outlives the call.
        unsafe {
            EnumWindows(collect, &mut list as *mut Vec<Hwnd> as isize);
        }
        list
    }

    fn rect_of(window: Hwnd) -> Option<Rect> {
        let mut rc = Rc::default();
        // SAFETY: `rc` is a RECT the function fills.
        let done = unsafe { GetWindowRect(window, &mut rc) };
        (done != 0).then_some(Rect {
            left: rc.left,
            top: rc.top,
            right: rc.right,
            bottom: rc.bottom,
        })
    }

    /// A window a person sees as a window of a program: visible, with a title, not owned by
    /// another window, not a tool window and not hidden by the system (a window of a store
    /// program that is not on the screen is "cloaked").
    fn is_program_window(window: Hwnd) -> bool {
        // SAFETY: plain queries about a window handle; a handle that has gone only fails.
        unsafe {
            if IsWindowVisible(window) == 0
                || GetWindowTextLengthW(window) == 0
                || GetWindow(window, GW_OWNER) != 0
                || GetWindowLongW(window, GWL_EXSTYLE) & WS_EX_TOOLWINDOW != 0
            {
                return false;
            }
            let mut cloaked: u32 = 0;
            let ask = DwmGetWindowAttribute(
                window,
                DWMWA_CLOAKED,
                &mut cloaked as *mut u32 as *mut c_void,
                4,
            );
            if ask == 0 && cloaked != 0 {
                return false;
            }
        }
        rect_of(window).is_some_and(|rect| rect.width() > 100 && rect.height() > 100)
    }

    fn process_of(window: Hwnd) -> u32 {
        let mut process: u32 = 0;
        // SAFETY: `process` is the u32 the function fills.
        unsafe {
            GetWindowThreadProcessId(window, &mut process);
        }
        process
    }

    pub fn visible_windows() -> Vec<isize> {
        all_windows()
            .into_iter()
            .filter(|window| is_program_window(*window))
            .collect()
    }

    fn area(window: Hwnd) -> i64 {
        rect_of(window).map_or(0, |rect| i64::from(rect.width()) * i64::from(rect.height()))
    }

    fn work_area() -> Option<Rect> {
        let mut rc = Rc::default();
        // SAFETY: `rc` is a RECT the function fills.
        let done = unsafe {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut Rc as *mut c_void, 0)
        };
        (done != 0).then_some(Rect {
            left: rc.left,
            top: rc.top,
            right: rc.right,
            bottom: rc.bottom,
        })
    }

    fn place(window: Hwnd, rect: Rect) {
        // SAFETY: moving a window handle; a handle that has gone only fails.
        unsafe {
            if IsZoomed(window) != 0 {
                ShowWindow(window, SW_RESTORE);
            }
            MoveWindow(window, rect.left, rect.top, rect.width(), rect.height(), 1);
        }
    }

    /// Waits for a new window (the largest one that shows up while the program starts, so a
    /// small window of its start is not taken for it) and places the two windows.
    pub fn dock(before: &[Hwnd]) {
        let ours = unsafe { GetCurrentProcessId() };
        let started = Instant::now();
        let mut chosen: Option<(Hwnd, i64, Instant)> = None;
        // A program may take a while (a CAD program often does), but not for ever.
        while started.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(300));
            for window in visible_windows() {
                if before.contains(&window) || process_of(window) == ours {
                    continue;
                }
                let size = area(window);
                if chosen.is_none_or(|(_, best, _)| size > best) {
                    chosen = Some((window, size, Instant::now()));
                }
            }
            // The window is settled when no larger one has shown up for two seconds.
            if chosen.is_some_and(|(_, _, since)| since.elapsed() > Duration::from_secs(2)) {
                break;
            }
        }
        let Some((program, _, _)) = chosen else {
            return;
        };
        let Some(screen) = work_area() else {
            return;
        };
        let (left, right) = split(screen);
        place(program, right);
        let own = visible_windows()
            .into_iter()
            .filter(|window| process_of(*window) == ours)
            .max_by_key(|window| area(*window));
        if let Some(own) = own {
            place(own, left);
        }
    }

    /// Where a window is now (for a test).
    #[cfg(test)]
    pub fn where_is(window: Hwnd) -> Option<Rect> {
        rect_of(window)
    }

    /// Asks a window to close (for a test that started a program).
    #[cfg(test)]
    pub fn close(window: Hwnd) {
        #[link(name = "user32")]
        extern "system" {
            fn PostMessageW(window: Hwnd, message: u32, w: usize, l: isize) -> i32;
        }
        const WM_CLOSE: u32 = 0x10;
        // SAFETY: posting a message to a window handle; a handle that has gone only fails.
        unsafe {
            PostMessageW(window, WM_CLOSE, 0, 0);
        }
    }
}

#[cfg(not(windows))]
mod system {
    pub fn visible_windows() -> Vec<isize> {
        Vec::new()
    }

    pub fn dock(_: &[isize]) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_is_split_in_two_without_a_gap() {
        let area = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let (left, right) = split(area);
        assert_eq!(left.right, right.left);
        assert_eq!(left.left, 0);
        assert_eq!(right.right, 1920);
        assert_eq!(left.width(), 864);
        assert_eq!(left.height(), 1040);
        // A work area that does not start at zero (a second screen, a bar on the left).
        let (left, right) = split(Rect {
            left: -1920,
            top: 40,
            right: 0,
            bottom: 1080,
        });
        assert_eq!(left.left, -1920);
        assert_eq!(left.right, right.left);
        assert_eq!(right.top, 40);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "starts Notepad and needs a desktop: cargo test -p open-eqms-demo docking -- --ignored"]
    fn a_started_program_is_placed_on_the_right_of_the_screen() {
        let ours = before().0;
        let mut child = std::process::Command::new("notepad.exe")
            .spawn()
            .expect("notepad");
        system::dock(&ours);
        let new: Vec<isize> = system::visible_windows()
            .into_iter()
            .filter(|window| !ours.contains(window))
            .collect();
        let moved = new
            .iter()
            .filter_map(|window| system::where_is(*window))
            .any(|rect| rect.left > 0 && rect.width() > 400);
        for window in &new {
            system::close(*window);
        }
        let _ = child.wait();
        assert!(!new.is_empty(), "no new window was seen");
        assert!(moved, "the new window is not on the right");
    }
}
