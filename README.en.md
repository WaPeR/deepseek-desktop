<p align="center">
  <img src="src-tauri/icons/icon.png" alt="DeepSeek Desktop icon" width="96" height="96">
</p>

<h1 align="center">DeepSeek Desktop</h1>

<p align="center"><strong>DeepSeek in its own window, light and native with Rust + Tauri 2.</strong></p>

<p align="center">
  <a href="https://github.com/WaPeR/deepseek-desktop/releases/latest"><img src="https://img.shields.io/github/v/release/WaPeR/deepseek-desktop?color=7b5cff&amp;label=release" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2ee6a8" alt="License: MIT"></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/platform-Windows-0078d4" alt="Platform: Windows"></a>
  <a href="#development"><img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri%202-dea584?logo=rust&amp;logoColor=white" alt="Built with Rust + Tauri 2"></a>
</p>

<p align="center"><a href="README.md">Español</a> · <strong>English</strong></p>

## Screenshots

<p align="center">
  <img src="docs/screenshot.png" width="82%" alt="DeepSeek Desktop 1.5.0 showing the DeepSeek sign-in screen">
</p>

<p align="center"><em>DeepSeek sign-in inside the app's own window (Windows).</em></p>

## What it is

**DeepSeek Desktop** is an unofficial desktop application for [DeepSeek](https://chat.deepseek.com/). Version **1.5.0** is built with **Rust** and **Tauri 2**: Rust is the language of the application core and Tauri is the framework that displays the DeepSeek website in the system's native webview (WebView2 on Windows).

DeepSeek is a powerful tool, but keeping it in a browser tab is not always convenient. This application provides a dedicated window, a system tray icon, persistent sign-in and a much lighter foundation than Electron, without giving up the official DeepSeek website.

> **Project origin:** the original [doxdk/deepseek-desktop](https://github.com/doxdk/deepseek-desktop), built with Electron, was created by **doxdk** and is released under the MIT license. This 1.5.0 version, rewritten with Rust and Tauri, is maintained by **WaPeR**.

> **Notice:** this is an unofficial application and is not affiliated with DeepSeek. Your use of DeepSeek is subject to its own terms and conditions.

## Features

- **Lightweight and native:** Rust + Tauri 2 using the system webview (WebView2 on Windows), instead of bundling a full browser.
- **Persistent session:** keeps your login and preferences across restarts.
- **Persistent window:** remembers the size, position and maximized state; the first launch opens at 1280 × 800.
- **Single instance:** opening another copy focuses the existing window.
- **Two Windows formats:** installer and portable `.exe` with no installation.
- **System tray:** the app can keep running in the background; the tray menu lets you show, hide, reload, open “About” and quit. Closing the window hides it in the tray.
- **Automatic language:** if the system language is Spanish, the local interface is shown in Spanish and the website opens in Spanish; for any other language, the website follows the system language and local text is shown in English.
- **Safe external links:** links outside DeepSeek open in the system browser.
- **Login pop-ups:** only authentication provider windows (Apple and Google) are allowed inside the application; GitHub and other links open in the system browser.
- **Localized context menu:** right-click to undo, redo, cut, copy, paste, select all and open links in the browser.
- **Localized error page:** if DeepSeek fails to load, a local page shows the error code, a retry button and an option to open DeepSeek in the browser.
- **Restricted permissions:** notifications and autoplay only on DeepSeek and authentication providers; camera and microphone only on DeepSeek; everything else is denied.
- **Downloads:** downloaded files are saved to the system Downloads folder.

## Requirements

- **Windows:** Windows 10 or later with WebView2 Runtime (included in Windows 11 and common on updated Windows 10).
- **macOS and Linux:** pending; no requirements or published builds yet.

## Installation

Each release includes an **installer** and a **portable build** for Windows. Choose whichever you prefer.

### Option 1: Installer (recommended for regular use)

1. Download `DeepSeek-1.5.0-Setup.exe` from the [Releases](https://github.com/WaPeR/deepseek-desktop/releases/latest) page.
2. Run the file and follow the wizard.
3. Open **DeepSeek Desktop** from the Start menu or the desktop shortcut.

The installer installs per user in `%LOCALAPPDATA%\DeepSeek Desktop`, creates shortcuts and lets you uninstall the app from “Installed apps”. The installer language follows the system language (Spanish or English).

### Option 2: Portable build (no installation)

1. Download `DeepSeek-1.5.0-Portable.exe`.
2. Save it to any folder or USB drive and run it directly.

The portable build does not install anything or create registry entries. Keep in mind that:

- It is a single portable `.exe` that does not require administrator permissions.
- It requires **WebView2 Runtime** (included in Windows 11 and in most updated Windows 10 systems; the installer checks/installs it if missing).
- Data and session are stored in `%LOCALAPPDATA%\com.waper.deepseek` and `%APPDATA%\com.waper.deepseek`, just like the installer.
- It has no automatic updates: download the new version to update.
- SmartScreen may show a warning because the executables are unsigned.

### macOS and Linux

There are **no builds** for macOS or Linux yet. They are pending future work; the application is intended to be portable to those systems with Tauri, but so far it has only been tested and packaged for Windows.

### Download verification (SHA256)

Each release includes a `SHA256SUMS.txt` file. For version **1.5.0**:

```text
0bb43cafbc5902cb691e4c52bbd03e021d3a6f6306b6b01659db1762b490a29b  DeepSeek-1.5.0-Setup.exe
c3c625f299cba8df57d9912929da22fe972e7b8f82095c699bcde728dcb0a8a6  DeepSeek-1.5.0-Portable.exe
```

On Windows you can verify them with PowerShell:

```powershell
Get-FileHash .\DeepSeek-1.5.0-Setup.exe -Algorithm SHA256
Get-FileHash .\DeepSeek-1.5.0-Portable.exe -Algorithm SHA256
```

## Usage

- On launch, the official DeepSeek website loads in its own window; sign in with your account just as you would in a browser (Google and Apple included).
- **Closing the window** does not quit the application: it hides in the system tray.
- The tray menu lets you **Show DeepSeek**, **Hide DeepSeek**, **Reload DeepSeek**, **About DeepSeek Desktop** and **Quit DeepSeek**.
- **Right-clicking** inside the window opens the localized context menu (undo, redo, cut, copy, paste, select all and open links in the browser).
- **Language** is detected automatically at startup: Spanish if the system uses `es-*`; English otherwise. The DeepSeek website keeps its own language selector; if it does not adapt automatically, you can change it in DeepSeek's settings.

## Privacy and security

- The application **does not collect data** and includes no proprietary telemetry.
- It only loads `https://chat.deepseek.com/` and the domains required for signing in.
- New windows that are not for authentication are sent to the system browser; allowed login windows are restricted to the provider domains.
- Browser permissions are limited to DeepSeek domains and authentication providers.
- Developer tools are disabled in production builds.
- The Windows application identifier (AUMID) is `com.waper.deepseek`.

## Development

### Build from source

Requirements: stable Rust (MSVC on Windows), WebView2 Runtime and, optionally, Node.js to use the Tauri CLI through `npx`.

1. Clone the repository:
   ```bash
   git clone https://github.com/WaPeR/deepseek-desktop.git
   ```
2. Enter the Tauri project folder (the one containing `src-tauri`):
   ```bash
   cd src-tauri
   ```
3. Run in development mode:
   ```bash
   cargo run
   ```
4. Build the release version and the NSIS installer:
   ```bash
   npx --yes @tauri-apps/cli@2 build
   ```
   Artifacts are generated in `target/release/deepseek-desktop.exe` and `target/release/bundle/nsis/`.

## Notes

- **Platform status:** Windows available (installer and portable build); macOS and Linux pending, no builds yet.
- **Changelog and releases:** release notes are published in [CHANGELOG.md](CHANGELOG.md); full 1.5.0 notes are available in [docs/releases/v1.5.0.md](docs/releases/v1.5.0.md). Each Windows release includes `DeepSeek-1.5.0-Setup.exe`, `DeepSeek-1.5.0-Portable.exe` and `SHA256SUMS.txt`.
- **No automatic updates:** download the new version to update.

## Credits

- Original Electron project: [doxdk](https://github.com/doxdk) and **La Cantera Studios**.
- Tauri/Rust version: **WaPeR**.
- Thanks also to everyone who has contributed ideas, testing and fixes.

## License

This project is distributed under the **MIT License**. See the [LICENSE](LICENSE) file for details.
