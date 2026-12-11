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
- **Cross-platform:** Windows, macOS and Linux.
- **System tray:** the app can keep running in the background; use the tray icon to show it, hide it, or quit.
- **Automatic language:** if the system language is Spanish, the local interface is shown in Spanish; otherwise, the system language is used for the website and English for local text.
- **Safe external links:** links that do not belong to DeepSeek open in your default browser.
- **Login pop-ups:** supports signing in with external providers (Google, Apple, etc.) in a secure window.
- **Official logo:** keeps DeepSeek's visual identity.

---

## 📥 **Installation**

### Option 1: Download the installer (recommended)

Go to the [Releases](https://github.com/WaPeR/deepseek-desktop/releases/latest) page and download the package for your system:

- **Windows:** `.exe` (NSIS)
- **macOS:** `.dmg`
- **Linux:** `.AppImage`, `.deb` or `.rpm`

### Option 2: Build from source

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
   npm run build:win       # Windows (.exe)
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
   ./DeepSeek-1.1.0.AppImage --no-sandbox
   ```
2. Use the `.deb` package (recommended):
   ```bash
   sudo dpkg -i DeepSeek_1.1.0_amd64.deb
   ```
3. Enable unprivileged user namespaces:
   ```bash
   sudo sysctl -w kernel.unprivileged_userns_clone=1
   ```

---

## 📝 **Changelog and releases**

Release notes are published in [CHANGELOG.md](CHANGELOG.md), **in Spanish first and English second**. When creating a release, use the [.github/RELEASE_NOTES_TEMPLATE.md](.github/RELEASE_NOTES_TEMPLATE.md) template to keep the same bilingual format.

---

## 🙏 **Acknowledgements**

Thanks to [doxdk](https://github.com/doxdk) and **La Cantera Studios** for the original project, and to everyone who has contributed ideas, testing and fixes.

---

## 📜 **License**

This project is distributed under the **MIT License**. See the [LICENSE](LICENSE) file for details.

---

Made with ❤️ by **doxdk & La Cantera Studios**, with community improvements.
