#![windows_subsystem = "windows"]
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use slint::ComponentHandle;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::ffi::OsStringExt;
use std::path::Path;
use std::thread;
use std::time::Duration;
use winapi::um::winuser::{GetForegroundWindow, GetWindowTextW};

slint::slint! {
    import { Button } from "std-widgets.slint";
    import { Palette } from "std-widgets.slint";
    component CustomBadge {
        in property <image> icon-source;
        in-out property <bool> checked: false;

        VerticalLayout {
            spacing: 8px;
            alignment: center;

            Image {
                source: root.icon-source;
                width: 28px;
                height: 28px;
                image-fit: contain;
                horizontal-alignment: center;
            }

            Rectangle {
                width: 20px;
                height: 20px;
                border-radius: 4px;
                border-width: 2px;
                border-color: root.checked ? #0078D4 : Palette.border;
                background: root.checked ? #0078D4 : Palette.control-background;

                if (root.checked) : Text {
                    text: "✓";
                    color: #000000;
                    font-size: 14px;
                    font-weight: 700;
                    horizontal-alignment: center;
                    vertical-alignment: center;
                }

                TouchArea {
                    clicked => { root.checked = !root.checked; }
                }
            }
        }
    }

    export component SetupWizard inherits Window {
        title: "First-Time Configuration Wizard";
        width: 450px;
        height: 280px;
        background: Palette.background;
        always-on-top: true;

        callback start-protection(bool, bool, bool, bool);

        GridLayout {
            padding: 24px;
            spacing: 20px;

            Row {
                Text {
                    text: "Choose what websites to block";
                    font-size: 16px;
                    font-weight: 700;
                    color: Palette.foreground;
                    colspan: 4;
                    wrap: word-wrap;
                    horizontal-alignment: center;
                }
            }

            Row {
                HorizontalLayout { alignment: center; youtube-badge := CustomBadge { icon-source: @image-url("assets/youtube.png"); checked: true; } }
                HorizontalLayout { alignment: center; insta-badge   := CustomBadge { icon-source: @image-url("assets/Instagram.png"); } }
                HorizontalLayout { alignment: center; fb-badge      := CustomBadge { icon-source: @image-url("assets/facebook.png"); } }
                HorizontalLayout { alignment: center; reddit-badge  := CustomBadge { icon-source: @image-url("assets/reddit.png"); } }
            }

            Row {
                Rectangle { colspan: 3; }

                Button {
                    text: "Start";
                    primary: true;
                    clicked => {
                        root.start-protection(
                            youtube-badge.checked,
                            insta-badge.checked,
                            fb-badge.checked,
                            reddit-badge.checked
                        );
                    }
                }
            }
        }
    }

    export component WarningWindow inherits Window {
        title: "No_YouTube_Allowed_Rust";
        width: 350px;
        height: 150px;
        background: Palette.background;
        always-on-top: true;
        callback close-action-triggered();

        VerticalLayout {
            padding: 15px;
            spacing: 10px;
            alignment: center;

            Text {
                text: "You are not allowed to watch this website!";
                font-size: 16px;
                horizontal-alignment: center;
                color: Palette.foreground;
            }

            Button {
                text: "OK";
                primary: true;
                clicked => {
                    root.close-action-triggered();
                }
            }
        }
    }
}

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).expect("failed to build enigo");
    let path_name = env::current_exe().unwrap();
    let script_name = path_name.file_name().unwrap().to_string_lossy();

    let config_path = "configuration.txt";

    if !Path::new(config_path).exists() {
        let wizard_ui = SetupWizard::new().unwrap();
        let wizard_weak = wizard_ui.as_weak();

        wizard_ui.on_start_protection(move |yt, insta, fb, reddit| {
            if let Some(ui) = wizard_weak.upgrade() {
                let mut file = File::create(config_path).unwrap();
                writeln!(file, "youtube={}", if yt { "block" } else { "not blocked" }).unwrap();
                writeln!(
                    file,
                    "instagram={}",
                    if insta { "block" } else { "not blocked" }
                )
                .unwrap();
                writeln!(
                    file,
                    "facebook={}",
                    if fb { "block" } else { "not blocked" }
                )
                .unwrap();
                writeln!(
                    file,
                    "reddit={}",
                    if reddit { "block" } else { "not blocked" }
                )
                .unwrap();

                ui.hide().unwrap();
            }
        });

        wizard_ui.run().unwrap();
    }

    let mut blocked_tags = Vec::new();
    if let Ok(file) = File::open(config_path) {
        let reader = BufReader::new(file);
        for line in reader.lines().flatten() {
            if let Some((tag, status)) = line.split_once('=') {
                if status == "block" {
                    blocked_tags.push(tag.trim().to_string());
                }
            }
        }
    }

    loop {
        thread::sleep(Duration::from_secs(2));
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
        if blocked_tags.iter().any(|tag| title.contains(tag)) {
            if title.contains(&script_name.to_lowercase())
                || title.contains("no_youtube_allowed_rust")
                || title.contains("first-time configuration wizard")
            {
                println!("Caught own thread scope. Ignoring.");
            } else {
                let browsers = ["chrome", "edge", "brave", "firefox", "zen", "safari"];
                if browsers.iter().any(|browser| title.contains(browser)) {
                    let warning_ui = WarningWindow::new().unwrap();
                    let warning_weak = warning_ui.as_weak();

                    warning_ui.on_close_action_triggered(move || {
                        if let Some(ui) = warning_weak.upgrade() {
                            ui.hide().unwrap();
                        }
                    });

                    warning_ui.run().unwrap();

                    let _ = enigo.key(Key::Control, Direction::Press);
                    let _ = enigo.key(Key::Unicode('w'), Direction::Click);
                    let _ = enigo.key(Key::Control, Direction::Release);
                }
            }
        }
    }
}
