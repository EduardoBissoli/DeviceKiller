use std::io::Write;

const COLOR_BLACK: &str = "\x1b[90m";
const COLOR_RED: &str = "\x1b[91m";
const COLOR_GREEN: &str = "\x1b[92m";
const COLOR_YELLOW: &str = "\x1b[93m";
const COLOR_BLUE: &str = "\x1b[94m";
const COLOR_MAGENTA: &str = "\x1b[95m";
const COLOR_CYAN: &str = "\x1b[96m";
const COLOR_WHITE: &str = "\x1b[97m";

#[cfg(target_os = "windows")]
fn clear() {
    std::Command::new("cmd")
        .args(["/C", "cls"])
        .status()
        .unwrap();
}

fn run_adb(args: &[&str]) {
    let status = std::process::Command::new("adb").args(args).status();

    match status {
        Ok(status) if status.success() => {}
        Ok(status) => {
            eprintln!("{:?}", status.code());
        }
        Err(e) => {
            eprintln!("Err {e}");
        }
    }
}
fn run_adb_output(args: &[&str]) -> Option<String> {
    match std::process::Command::new("adb").args(args).output() {
        Ok(output) => {
            if !output.status.success() {
                eprintln!("Err ADB: {}", String::from_utf8_lossy(&output.stderr));
            }

            Some(String::from_utf8_lossy(&output.stdout).into_owned())
        }
        Err(e) => {
            eprintln!("Unable to execute ADB: {e}");
            None
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn clear() {
    print!("\x1B[2J\x1B[3J\x1B[H");
    std::io::Write::flush(&mut std::io::stdout()).unwrap();
}

fn draw(color: &str) {
    print!("\x1b[1m");
    print!("{color}");

    println!(
        r#"
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣀⣤⣶⣶⣶⣶⣶⣶⣦⣄⡀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⣾⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣀⣀⣀⡀⠀⠀⠀⠀⠀⢀⣈⣿⣶⣿⣿⣿⡿⢿⣿⡿⠛⠙⠻⣿⣿⡇⠀⠀
⠀⠀⠀⠀⠀⣀⣤⣤⣶⣶⣆⣀⣤⣄⡀⠀⠀⠀⢀⣤⣶⣿⣿⣿⣿⣿⣿⣿⣦⣄⠀⢀⣿⣿⣿⣿⡿⠿⠚⠀⢀⣾⣧⡀⠀⠀⠀⠀⠑⠄⠀
⠀⠀⠀⣤⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣤⣰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣜⠇⣇⠹⠋⠀⠀⠀⠀⢨⣿⠿⢦⡀⠀⠀⠀⠀⡀⠀         ______  _______ _    _ _____ _______ _______
⠀⠀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡆⣿⣏⠀⠀⠀⠀⣀⣿⠇⠀⠀⢷⣆⣸⣀⣰⣿⣇         |     \ |______  \  /    |   |       |______
⠀⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣸⣿⣿⣷⣶⡾⢟⠁⠀⠀⢀⠀⣹⣟⡉⠀⠈⠻         |_____/ |______   \/   __|__ |_____  |______
⢀⣿⡏⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠛⠉⠉⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⣾⣤⣤⣴⣾⣿⣿⣾⡆⠀⠀⠀                                                     
⠀⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣿⣿⣿⠿⣿⣿⠁⠀⠀⠀⠀⢸⣿⣿⣿⠇⠀⠀⠙⣿⠛⢙⣛⠿⢿⣿⣿⣿⡯⠿⠿⠏⠏⢃⠀⠀⠀         
⠀⢠⡏⠁⠀⠀⠀⠙⣻⣿⣿⣿⡿⠿⠻⠿⡛⡀⣾⣿⣦⣤⡄⣀⣀⣰⣿⠟⣿⣂⠀⠀⠀⣷⠀⣺⣿⣧⢈⣥⣿⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀         _     _ _____               _______  ______ 
⢀⡆⢄⡄⠀⢀⣠⣴⣿⣿⣿⠿⠀⠀⠀⠀⠈⢣⣿⣿⣿⣿⣷⣿⣿⣿⣿⠀⢘⣿⣷⣶⣾⣿⡆⠸⠿⢿⣿⠟⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀         |____/    |   |      |      |______ |_____/ 
⢿⢿⣿⣷⣴⣿⣿⣿⠟⠁⢸⣧⡄⠀⠀⣀⣴⡷⠻⢿⣿⣿⣿⣿⣿⣿⣧⣠⣤⣿⣿⣿⣿⣿⣿⠀⠀⠈⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀         |    \_ __|__ |_____ |_____ |______ |    \_ 
⢨⢻⣿⣿⣿⣿⣿⡃⢀⣀⢀⣯⣿⣿⣶⣿⣿⡇⠀⠀⠉⠉⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠻⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⢸⣿⣿⣿⣿⣿⣾⣯⣴⣿⣿⢿⣿⣿⡿⠃⠀⠀⠀⠘⢾⣿⡟⡿⠛⠛⠛⢿⣿⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠐⠿⠿⣿⢿⡿⢿⣿⣿⣿⣿⣽⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠁⠀⠀⠀⠀⠀⠀⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠛⠛⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    "#
    );
}
fn main() {
    let mut mode = String::new();

    clear();
    draw(COLOR_RED);

    println!("Which device are you going to use ?\n");
    println!("\x1b[92m01 - Android");
    println!("\x1b[94m02 - Windows");
    println!("\x1b[90m03 - Linux");
    println!("\x1b[97m03 - MacOS\n");
    println!("\x1b[91m0 - Kill Device Killer\n");

    print!("\x1b[91m");

    loop {
        let mut user_request = String::new();
        std::io::stdin().read_line(&mut user_request).unwrap();

        match user_request.trim() {
            "1" => {
                clear();
                draw(COLOR_GREEN);
                println!(
                    "\x1b[92mWARNING !!! Use your phone's developer mode with USB debugging enabled for this mode to function correctly. Additionally, you will need to have the ADB tools downloaded on your operating system.\nFor installation, download `android-tools` using your Linux distribution's package manager, or—if you are using Windows—run \"winget install --id Google.PlatformTools --exact\" in PowerShell.\n\nOnly one device accept !"
                );
                println!();
                println!("Android Options: ");
                println!();
                println!("01 - adb devices - list all connected devices");
                println!("02 - adb shell pm list packages -3 - list all apps of this device");
                println!("03 - adb shell top -d 1 - list all apps of this device in real time");
                println!("04 - adb shell dumpsys window - foreground apps");
                println!("05 - adb shell pm uninstall --user 0 <package-name> - uninstall apps");
                println!("06 - adb reboot - reboot your device");
                println!("07 - adb shell reboot -p - shutdown your devide");
                println!("08 - adb reboot recovery - reboot in recovery mode");
                println!("09 - adb reboot bootloader - reboot in bootloader mode");
                println!();
                println!("10 - adb shell wm size reset - reset resolution to default");
                println!("11 - adb shell wm size - check current resolution");
                println!("12 - adb shell wm size 480x854 - Change your resolution to 480x854");
                println!("13 - adb shell wm size 540x960 - Change your resolution to 540x960");
                println!("14 - adb shell wm size 720x1280 - Change your resolution to 720x1280");
                println!("15 - adb shell wm size 720x1600 - Change your resolution to 720x1600");
                println!("16 - adb shell wm size 1080x1920 - Change your resolution to 1080x1920");
                println!("17 - adb shell wm size 1080x2400 - Change your resolution to 1080x2400");
                println!("18 - adb shell wm size 1440x2560 - Change your resolution to 1440x2560");
                println!("19 - adb shell wm size 1440x3200 - Change your resolution to 1440x3200");
                println!("20 - adb shell wm size 2160x3840 - Change your resolution to 2160x3840");
                println!();
                println!("21 - adb shell wm density reset - Reset DPI to default");
                println!("22 - adb shell wm density - Check current DPI");
                println!("23 - adb shell wm density 120 - Change DPI to 120");
                println!("24 - adb shell wm density 160 - Change DPI to 160");
                println!("25 - adb shell wm density 240 - Change DPI to 240");
                println!("26 - adb shell wm density 320 - Change DPI to 320");
                println!("27 - adb shell wm density 360 - Change DPI to 360");
                println!("28 - adb shell wm density 420 - Change DPI to 420");
                println!("29 - adb shell wm density 480 - Change DPI to 480");
                println!("30 - adb shell wm density 560 - Change DPI to 560");
                println!("31 - adb shell wm density 640 - Change DPI to 640");
                println!();
                println!("0 - exit Android Mode\n");

                mode = "android".to_string();

                while mode == "android" {
                    let mut android_request = String::new();
                    std::io::stdin().read_line(&mut android_request).unwrap();

                    match android_request.trim() {
                        "1" => {
                            run_adb(&["devices", "-l"]);
                        }
                        "2" => {
                            run_adb(&["shell", "pm", "list", "packages", "-3"]);
                        }
                        "3" => {
                            run_adb(&["shell", "top", "-d", "1"]);
                        }
                        "4" => {
                            let Some(output) = run_adb_output(&["shell", "dumpsys", "window"])
                            else {
                                println!("Unable to retrieve foreground apps.");
                                continue;
                            };

                            let mut found = false;

                            for line in output.lines() {
                                if line.contains("mCurrentFocus") || line.contains("mFocusedApp") {
                                    println!("{line}");
                                    found = true;
                                }
                            }

                            if !found {
                                println!("No foreground window found.");
                            }
                        }
                        "5" => {
                            let mut package = String::new();

                            print!("Write the package name: ");
                            let _ = std::io::stdout().flush();

                            if std::io::stdin().read_line(&mut package).is_err() {
                                eprintln!("Error reading the package.");
                                return;
                            }

                            let package = package.trim();

                            if package.is_empty() {
                                println!("Invalid Name.");
                                return;
                            }

                            println!("Uninstalling {package}...\n");

                            let status = std::process::Command::new("adb")
                                .args([
                                    "shell",
                                    "cmd",
                                    "package",
                                    "uninstall",
                                    "--user",
                                    "0",
                                    package,
                                ])
                                .status();

                            match status {
                                Ok(status) if status.success() => {
                                    println!("Command executed.");
                                }
                                Ok(status) => {
                                    println!("Uninstallation failed: {:?}", status.code());
                                }
                                Err(e) => {
                                    println!("Error executing ADB: {e}");
                                }
                            }
                        }
                        "6" => run_adb(&["reboot"]),
                        "7" => run_adb(&["shell", "reboot", "-p"]),
                        "8" => run_adb(&["reboot", "recovery"]),
                        "9" => run_adb(&["reboot", "bootloader"]),
                        "10" => run_adb(&["shell", "wm", "size", "reset"]),
                        "11" => run_adb(&["shell", "wm", "size"]),
                        "12" => run_adb(&["shell", "wm", "size", "480x854"]),
                        "13" => run_adb(&["shell", "wm", "size", "540x960"]),
                        "14" => run_adb(&["shell", "wm", "size", "720x1280"]),
                        "15" => run_adb(&["shell", "wm", "size", "720x1600"]),
                        "16" => run_adb(&["shell", "wm", "size", "1080x1920"]),
                        "17" => run_adb(&["shell", "wm", "size", "1080x2400"]),
                        "18" => run_adb(&["shell", "wm", "size", "1440x2560"]),
                        "19" => run_adb(&["shell", "wm", "size", "1440x3200"]),
                        "20" => run_adb(&["shell", "wm", "size", "2160x3840"]),
                        "21" => run_adb(&["shell", "wm", "density", "reset"]),
                        "22" => run_adb(&["shell", "wm", "density"]),
                        "23" => run_adb(&["shell", "wm", "density", "120"]),
                        "24" => run_adb(&["shell", "wm", "density", "160"]),
                        "25" => run_adb(&["shell", "wm", "density", "240"]),
                        "26" => run_adb(&["shell", "wm", "density", "320"]),
                        "27" => run_adb(&["shell", "wm", "density", "360"]),
                        "28" => run_adb(&["shell", "wm", "density", "420"]),
                        "29" => run_adb(&["shell", "wm", "density", "480"]),
                        "30" => run_adb(&["shell", "wm", "density", "560"]),
                        "31" => run_adb(&["shell", "wm", "density", "640"]),
                        "0" => {
                            mode = "Normal".to_string();
                            clear();
                            draw(COLOR_RED);

                            println!("Which device are you going to use ?\n");
                            println!("\x1b[92m01 - Android");
                            println!("\x1b[94m02 - Windows");
                            println!("\x1b[90m03 - Linux");
                            println!("\x1b[97m03 - MacOS\n");
                            println!("\x1b[91m0 - Kill Device Killer\n");

                            print!("\x1b[91m");
                        }
                        _ => {
                            println!("write a valid number !")
                        }
                    }
                }
            }
            "0" => {
                return;
            }
            _ => {
                println!("write a valid number !")
            }
        }
    }
}
