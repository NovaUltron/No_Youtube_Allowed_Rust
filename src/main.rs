#![windows_subsystem = "windows"]
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::env;
use std::os::windows::ffi::OsStringExt;
use std::thread;
use std::time::Duration;
use winapi::um::winuser::{GetForegroundWindow, GetWindowTextW};

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).expect("failed to build enigo");
    let path_name = env::current_exe().unwrap();
    let script_name = path_name.file_name().unwrap().to_string_lossy();

    loop {
        thread::sleep(Duration::from_secs(3));
        let mut title = String::new();

        unsafe {
            let hwnd = GetForegroundWindow();
            if !hwnd.is_null() {
                let mut buffer = [0u16; 512];
                let len = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);

                if len > 0 {
                    let os_str = std::ffi::OsString::from_wide(&buffer[..len as usize]);
                    title = os_str.to_string_lossy().to_lowercase();
                }
            }
        }

        if title.contains("youtube") {
            if title.contains(&script_name.to_lowercase()) {
                println!("i am gonna close my self");
            } else {
                let browsers = ["chrome", "edge", "brave", "firefox", "zen", "safari"];
                if browsers.iter().any(|browser| title.contains(browser)) {
                    println!("closing youtube tab");
                    let _ = enigo.key(Key::Control, Direction::Press);
                    let _ = enigo.key(Key::Unicode('w'), Direction::Click);
                    let _ = enigo.key(Key::Control, Direction::Release);
                }
            }
        }
    }
}
