# DeepSeek Desktop 🚀

[Español](README.md) | **English**

**DeepSeek Desktop** is an unofficial, cross-platform desktop application that brings [DeepSeek](https://chat.deepseek.com/) directly to your computer. It is designed to be simple and convenient: it opens DeepSeek in a native window, keeps your session signed in, and adapts to your system language.

> Based on [doxdk/deepseek-desktop](https://github.com/doxdk/deepseek-desktop), released under the MIT license.

---

## 🌟 **Why DeepSeek Desktop?**

DeepSeek is a powerful tool, but keeping it in a browser tab is not always convenient. This application provides a dedicated window, a system tray icon, and faster access without giving up the official DeepSeek website.

---

## 🖥️ **Features**

- **Native desktop experience:** access DeepSeek from a desktop window, without browser tabs.
- **Persistent session:** keeps your login and preferences across restarts.
- **Persistent window:** remembers the size, position and maximized state; the first launch opens at 1280 × 800.
- **Cross-platform:** Windows, macOS and Linux.
- **Two Windows formats:** classic installer and a portable `.exe` with no installation.
- **System tray:** the app can keep running in the background; use the tray icon to show it, hide it, or quit.
- **Automatic language:** if the system language is Spanish, the local interface is shown in Spanish; otherwise, the system language is used for the website and English for local text.
- **Safe external links:** links that do not belong to DeepSeek open in your default browser.
- **Context menu:** right-click to cut, copy, paste and select text, and to open links in the browser.
- **Login pop-ups:** supports signing in with external providers (Google, Apple, etc.) in a secure window.
- **Official logo:** keeps DeepSeek's visual identity.

---

## 📥 **Installation**

Each release includes a **installer** and a **portable build** for Windows. Choose whichever you prefer.

### Option 1: Installer (recommended for regular use)

1. Download `DeepSeek Setup 1.1.1.exe` from the [Releases](https://github.com/WaPeR/deepseek-desktop/releases/latest) page.
2. Run the file and follow the wizard.
3. Open **DeepSeek Desktop** from the Start menu or the desktop shortcut.

The installer creates shortcuts and lets you uninstall the app from “Installed apps”.

### Option 2: Portable build (no installation)

1. Download `DeepSeek-1.1.1-Portable.exe`.
2. Save it to any folder or USB drive and run it directly.

The portable build does not install anything or create registry entries. Keep in mind that:

- It is a single self-extracting `.exe`: it unpacks to `%TEMP%` on launch, so the first start may take a little longer.
- Data and session are stored in `%APPDATA%\deepseek-desktop`, just like the installer. It does not require administrator permissions.
- It has no automatic updates: download the new version to update.
- SmartScreen may show a warning because the file is unsigned.

### Option 3: macOS and Linux

- **macOS:** download the `.dmg`.
- **Linux:** download `.AppImage`, `.deb` or `.rpm`.

### Option 4: Build from source

1. Clone the repository:
   ```bash
   git clone https://github.com/WaPeR/deepseek-desktop.git
   ```
2. Enter the directory:
   ```bash
   cd deepseek-desktop
   ```
3. Install dependencies:
   ```bash
   npm install
   ```
4. Build for your platform:
   ```bash
   npm run build
   ```
   You can also build a specific format:
   ```bash
   npm run build:win       # Windows: installer + portable
   npm run build:portable  # Windows portable .exe only
   npm run build:mac       # macOS (.dmg)
   npm run build:deb       # Debian/Ubuntu (.deb)
   npm run build:rpm       # Fedora/RHEL (.rpm)
   npm run build:appimage  # Portable AppImage
   ```
   Installers are generated in the `dist/` folder.

5. To run the application in development mode:
   ```bash
   npm start
   ```

---

## 🛠️ **System requirements**

- **Windows:** Windows 10 or later.
- **macOS:** macOS 10.13 or later.
- **Linux:** any modern distribution supporting AppImage, `.deb` or `.rpm`.

---

## 🌐 **Language**

The application detects the system language at startup:

- If the system uses **Spanish** (`es-*`), the local interface is shown in Spanish.
- If it uses another language, the local interface is shown in **English** and the DeepSeek website receives the system language (`Accept-Language`) so it can adapt.
- The DeepSeek website has its own language selector; if it does not adapt automatically, you can change it in DeepSeek's settings.

---

## 🔒 **Privacy and security**

- The application **does not collect data** and includes no proprietary telemetry.
- It only loads `https://chat.deepseek.com/` and the domains required for signing in.
- New windows are opened with context isolation and without Node.js integration.
- External links open in the system browser, not inside the application.
- Browser permissions (notifications, microphone, etc.) are restricted to DeepSeek domains.

> **Notice:** this is an unofficial application and is not affiliated with DeepSeek. Your use of DeepSeek is subject to its own terms and conditions.

---

## 🧰 **Troubleshooting (Linux)**

### AppImage sandbox error

If you see an error such as `FATAL:setuid_sandbox_host.cc` or `The SUID sandbox helper binary was found, but is not configured correctly`, it usually happens on systems with restricted user namespaces (for example, Ubuntu 24.04+).

**Solutions:**

1. Run the AppImage with `--no-sandbox`:
   ```bash
   ./DeepSeek-1.1.1.AppImage --no-sandbox
   ```
2. Use the `.deb` package (recommended):
   ```bash
   sudo dpkg -i DeepSeek_1.1.1_amd64.deb
   ```
3. Enable unprivileged user namespaces:
   ```bash
   sudo sysctl -w kernel.unprivileged_userns_clone=1
   ```

---

## 📝 **Changelog and releases**

Release notes are published in [CHANGELOG.md](CHANGELOG.md), **in Spanish first and English second**. On GitHub, English is shown inside a `<details>` collapsible block so the release stays clean and Spanish is the first thing visitors see.

When creating a release, use the [.github/RELEASE_NOTES_TEMPLATE.md](.github/RELEASE_NOTES_TEMPLATE.md) template to keep the same bilingual format.

Each Windows release includes:

- `DeepSeek Setup X.Y.Z.exe` — NSIS installer.
- `DeepSeek-X.Y.Z-Portable.exe` — portable build with no installation.

---

## 🙏 **Acknowledgements**

Thanks to [doxdk](https://github.com/doxdk) and **La Cantera Studios** for the original project, and to everyone who has contributed ideas, testing and fixes.

---

## 📜 **License**

This project is distributed under the **MIT License**. See the [LICENSE](LICENSE) file for details.

---

Made with ❤️ by **doxdk & La Cantera Studios**, with community improvements.
