use slint::ComponentHandle;
use std::env;
use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::Path;
use std::process::{self, Command};
use std::thread;
use std::time::Duration;

slint::slint! {
    import { Button, ProgressIndicator } from "std-widgets.slint";
    import { Palette } from "std-widgets.slint";

    export component UpdaterWindow inherits Window {
        title: "Software Update Assistant";
        min-width: 400px;
        min-height: 250px;
        background: Palette.background;

        in-out property <bool> is-checking: false;
        in-out property <string> status-text: "Click below to check for updates.";

        callback check-for-updates-clicked();

        VerticalLayout {
            padding: 30px;
            spacing: 20px;
            alignment: center;

            Text {
                text: root.status-text;
                font-size: 16px;
                font-weight: 700;
                color: Palette.foreground;
                horizontal-alignment: center;
                wrap: word-wrap;
            }

            if (root.is-checking) : HorizontalLayout {
                alignment: center;
                ProgressIndicator { width: 50px; height: 50px; }
            }

            if (!root.is-checking) : HorizontalLayout {
                alignment: center;
                Button {
                    text: "Check for Updates";
                    primary: true;
                    clicked => {
                        root.is-checking = true;
                        root.status-text = "Contacting GitHub API...";
                        root.check-for-updates-clicked();
                    }
                }
            }
        }
    }
}

#[derive(serde::Deserialize)]
struct GitHubRelease {
    tag_name: String,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let current_exe = env::current_exe().unwrap();
    
    if !current_exe.to_string_lossy().contains("AppData\\Local\\Temp") {
        let temp_dir = env::temp_dir();
        let target_temp_exe = temp_dir.join("No_YouTube_Allowed_Updater_Active.exe");
        
        let original_working_dir = env::current_dir().unwrap().to_string_lossy().into_owned();
        fs::copy(&current_exe, &target_temp_exe).unwrap();

        Command::new(&target_temp_exe)
            .arg("--from-workspace")
            .arg(original_working_dir)
            .spawn()
            .unwrap();

        process::exit(0);
    }

    let target_workspace_path = args.get(2).cloned().unwrap_or_else(|| ".".to_string());

    let updater_ui = UpdaterWindow::new().unwrap();
    let updater_weak = updater_ui.as_weak();

    updater_ui.on_check_for_updates_clicked(move || {
        let ui_handle = updater_weak.clone();
        let workspace_dir = target_workspace_path.clone();
        
        thread::spawn(move || {
            let local_version = "2.8"; 
            let client = reqwest::blocking::Client::new();
            
            let response = client.get("https://github.com")
                .header("User-Agent", "No_YouTube_Allowed_Updater")
                .send();

            match response {
                Ok(res) => {
                    if let Ok(release_data) = res.json::<GitHubRelease>() {
                        let remote_version = release_data.tag_name.trim();

                        if remote_version != local_version {
                            let _ = slint::invoke_from_event_loop(move || {
                                let ui = ui_handle.upgrade().unwrap();
                                ui.set_status_text("Downloading updated master repository archive...".into());
                            });

                            let zip_url = format!(
                                "https://github.com{}.zip",
                                remote_version
                            );
                            
                            if let Ok(zip_res) = client.get(&zip_url).send() {
                                if let Ok(bytes) = zip_res.bytes() {
                                    
                                    let _ = Command::new("taskkill")
                                        .args(&["/F", "/IM", "no_youtube_allowed.exe"])
                                        .output();
                                    
                                    thread::sleep(Duration::from_millis(600));

                                    let clean_target = Path::new(&workspace_dir);
                                    if clean_target.exists() && clean_target.is_dir() {
                                        let _ = fs::remove_dir_all(clean_target);
                                    }
                                    let _ = fs::create_dir_all(clean_target);

                                    let reader = Cursor::new(bytes);
                                    if let Ok(mut archive) = zip::ZipArchive::new(reader) {
                                        for i in 0..archive.len() {
                                            if let Ok(mut file) = archive.by_index(i) {
                                                let raw_path = match file.enclosed_name() {
                                                    Some(path) => path.to_owned(),
                                                    None => continue,
                                                };

                                                let destination_path = clean_target.join(&raw_path);

                                                if raw_path.is_dir() {
                                                    fs::create_dir_all(&destination_path).unwrap();
                                                } else {
                                                    if let Some(p) = destination_path.parent() {
                                                        if !p.exists() {
                                                            fs::create_dir_all(&p).unwrap();
                                                        }
                                                    }
                                                    let mut outfile = File::create(&destination_path).unwrap();
                                                    io::copy(&mut file, &mut outfile).unwrap();
                                                }
                                            }
                                        }
                                    }

                                    let new_exe_path = clean_target.join(format!(
                                        "No_YouTube_Allowed_Rust-{}/target/release/no_youtube_allowed.exe",
                                        remote_version
                                    ));
                                    
                                    if new_exe_path.exists() {
                                        let _ = Command::new(&new_exe_path)
                                            .current_dir(clean_target)
                                            .spawn();
                                    }

                                    println!("Master update complete. Closing updater process thread.");
                                    process::exit(0);
                                }
                            }
                        } else {
                            let _ = slint::invoke_from_event_loop(move || {
                                let ui = ui_handle.upgrade().unwrap();
                                ui.set_is_checking(false);
                                ui.set_status_text("You are fully up to date with the Master branch!".into());
                            });
                        }
                    }
                }
                Err(_) => {
                    let _ = slint::invoke_from_event_loop(move || {
                        let ui = ui_handle.upgrade().unwrap();
                        ui.set_is_checking(false);
                        ui.set_status_text("Network connection failed.".into());
                    });
                }
            }
        });
    });

    updater_ui.run().unwrap();
}
