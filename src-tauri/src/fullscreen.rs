/// Returns true if a fullscreen application, game, or presentation is currently active.
#[cfg(target_os = "windows")]
pub fn is_fullscreen_active() -> bool {
    #[link(name = "shell32")]
    extern "system" {
        fn SHQueryUserNotificationState(pquns: *mut i32) -> i32;
    }

    let mut state: i32 = 0;
    let hr = unsafe { SHQueryUserNotificationState(&mut state) };
    // S_OK == 0; QUNS_BUSY = 2, QUNS_RUNNING_D3D_FULL_SCREEN = 3, QUNS_PRESENTATION_MODE = 4
    hr == 0 && matches!(state, 2 | 3 | 4)
}

#[cfg(target_os = "macos")]
pub fn is_fullscreen_active() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayIsCaptured(display: u32) -> i32;
    }

    if unsafe { CGDisplayIsCaptured(CGMainDisplayID()) != 0 } {
        return true;
    }

    // Best-effort check for macOS Spaces fullscreen windows.
    let script = r#"tell application "System Events"
        set frontApp to first application process whose frontmost is true
        try
            return value of attribute "AXFullScreen" of front window of frontApp
        on error
            return false
        end try
    end tell"#;

    std::process::Command::new("osascript")
        .args(["-e", script])
        .output()
        .map(|out| {
            out.status.success()
                && String::from_utf8_lossy(&out.stdout).trim() == "true"
        })
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
pub fn is_fullscreen_active() -> bool {
    use std::process::Command;

    if std::env::var_os("DISPLAY").is_none() {
        return false;
    }

    let Ok(root_out) = Command::new("xprop")
        .args(["-root", "_NET_ACTIVE_WINDOW"])
        .output()
    else {
        return false;
    };

    if !root_out.status.success() {
        return false;
    }

    let root_text = String::from_utf8_lossy(&root_out.stdout);
    let Some(win_id) = root_text
        .split_whitespace()
        .last()
        .filter(|s| s.starts_with("0x") && *s != "0x0")
    else {
        return false;
    };

    let Ok(state_out) = Command::new("xprop")
        .args(["-id", win_id, "_NET_WM_STATE"])
        .output()
    else {
        return false;
    };

    state_out.status.success()
        && String::from_utf8_lossy(&state_out.stdout).contains("_NET_WM_STATE_FULLSCREEN")
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn is_fullscreen_active() -> bool {
    false
}
