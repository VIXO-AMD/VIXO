//! One console program that is also a window. The window gives its console up; `play` makes sure
//! it has one, and keeps it open at the end when it was made for this run alone.

use std::{fs::OpenOptions, io::Write, os::windows::io::IntoRawHandle};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::Console::{
    AllocConsole, FreeConsole, GetConsoleProcessList, GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE,
    STD_OUTPUT_HANDLE, SetStdHandle,
};

/// How many processes share this console; 0 without one.
fn sharers() -> u32 {
    let mut ids = [0u32; 2];
    // SAFETY: room for as many ids as said.
    unsafe { GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32) }
}

/// For the window: no console, and no handles left pointing at the one given up, so that the
/// programs it starts get their own.
pub fn detach() {
    // SAFETY: before any other thread; a null handle reads as "none".
    unsafe {
        FreeConsole();
        for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            SetStdHandle(which, std::ptr::null_mut());
        }
    }
}

/// For `play`, started by the window or a shortcut: a console to speak in.
pub fn ensure() {
    if sharers() == 0 {
        // SAFETY: no console yet.
        unsafe { AllocConsole() };
    }
    for (which, device) in [(STD_INPUT_HANDLE, "CONIN$"), (STD_OUTPUT_HANDLE, "CONOUT$"), (STD_ERROR_HANDLE, "CONOUT$")] {
        // SAFETY: reading our own handle.
        let now = unsafe { GetStdHandle(which) };
        if now.is_null() || now == INVALID_HANDLE_VALUE {
            if let Ok(file) = OpenOptions::new().read(true).write(true).open(device) {
                // SAFETY: the handle stays open for the life of the process.
                unsafe { SetStdHandle(which, file.into_raw_handle()) };
            }
        }
    }
}

/// What `pause` in series-x.cmd did: a window made for this run alone stays until a key is pressed.
pub fn pause_if_own() {
    if sharers() == 1 {
        print!("Press Enter to close this window . . . ");
        let _ = std::io::stdout().flush();
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}
