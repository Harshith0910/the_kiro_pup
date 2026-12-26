# Kiro — Lightweight Hydration Reminder

Meet **Kiro**, an original chubby animated puppy who lives quietly in your system tray and runs across the edge of your screen when it is time to drink water.

## Features

- **Ultra-lightweight & offline:** Built with Tauri v2 and plain HTML/CSS/JS (no frontend framework, no Node.js required). Zero windows exist between reminders — the WebView is completely destroyed after each dismissal while a `Condvar`-sleeping Rust timer keeps idle CPU near zero.
- **Original inline SVG character:** Floppy ears, wagging tail, teal collar with water-drop tag, reusable water bottle, smooth breathing, blinking, cursor-following eyes, head tilt, drinking, happy zoomies, and comical play-dead flop.
- **Escalating reminders:**
  - **0 min:** Kiro runs in holding a water bottle with **I drank** and **Snooze 5 min** buttons.
  - **1 min:** Ears droop and he softly whines.
  - **2 min:** Big watery puppy eyes and a playful double bark.
  - **3 min:** Dramatically plays dead until drinking revives him with zoomies.
- **Interactive:** Click Kiro to pet him, drag him anywhere on screen, and release to watch him bounce.
- **Synthesized Web Audio:** Procedural cartoon barks, squeaks, whines, gulps, and snooze chimes — zero external audio files or copyrighted clips.
- **System tray extras:** Test reminder (demos), Pause/Resume, Mute/Unmute, configurable interval (15 / 30 / 45 / 60 / 90 min), daily glass count, and streak saved locally.
- **Fullscreen quiet mode:** Automatically delays reminders while fullscreen apps, games, or presentations are active.

## Quick Start (Windows)

```powershell
# 1. Install Tauri v2 CLI (one-time)
cargo install tauri-cli --version "^2" --locked

# 2. Generate .ico / .png / .icns icons from the SVG icon (required before first build)
cd the_kiro_pup
cargo tauri icon src-tauri/icons/icon.svg

# 3. Verify Rust backend compiles
cargo check --manifest-path src-tauri/Cargo.toml

# 4. Run in development mode (lives in system tray; left-click or right-click -> Test reminder)
cargo tauri dev

# 5. Build standalone executable & Windows installers
cargo tauri build
```

Built installers are written to `src-tauri/target/release/bundle/`.

## Platform Notes

- **Windows:** Fullscreen detection uses `SHQueryUserNotificationState` (`shell32.dll`). Left-clicking the tray icon triggers Kiro; right-clicking opens the tray menu. Local data is stored at `%APPDATA%\com.kiro.hydration\kiro_data.json`.
- **macOS:** Dock icon is hidden (`Accessory` activation policy). Exclusive fullscreen games are detected via `CoreGraphics`; Spaces fullscreen detection queries `System Events` via `osascript` (macOS may prompt once for Automation/Accessibility permission).
- **Linux:** Fullscreen detection checks `_NET_WM_STATE_FULLSCREEN` via `xprop` on X11/XWayland. Native Wayland window positioning and global cursor queries depend on compositor support; local cursor tracking works automatically as a fallback.

## License

MIT — see [LICENSE](LICENSE).
