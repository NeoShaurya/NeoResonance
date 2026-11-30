use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "NeoResonance";

pub fn is_autostart_enabled() -> bool {
    let output = Command::new("reg")
        .args(["query", REG_KEY, "/v", APP_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    match output {
        Ok(out) => out.status.success(),
        Err(_) => false,
    }
}

pub fn set_autostart(enable: bool) -> Result<(), String> {
    if enable {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("Failed to get current executable path: {}", e))?;
        let exe_str = exe_path.to_str().ok_or("Invalid UTF-8 in executable path")?;

        let quoted = format!("\"{}\"", exe_str);

        let status = Command::new("reg")
            .args(["add", REG_KEY, "/v", APP_NAME, "/t", "REG_SZ", "/d", &quoted, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("Failed to execute reg.exe: {}", e))?;

        if status.success() {
            Ok(())
        } else {
            Err("Failed to add registry key for autostart".into())
        }
    } else {
        let _ = Command::new("reg")
            .args(["delete", REG_KEY, "/v", APP_NAME, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();

        // Also remove from startup folder if any shortcut was placed there
        if let Ok(appdata) = std::env::var("APPDATA") {
            let startup_lnk = std::path::PathBuf::from(appdata)
                .join(r"Microsoft\Windows\Start Menu\Programs\Startup\NeoResonance.lnk");
            let _ = std::fs::remove_file(startup_lnk);
        }

        Ok(())
    }
}
