# Registro de cambios / Changelog

Todas las novedades se documentan primero en castellano y después en inglés. En GitHub, el inglés se muestra dentro de un desplegable `<details>`.
All changes are documented in Spanish first and English second. On GitHub, English is shown inside a `<details>` collapsible block.

---

## [1.5.0] — 2026-12-25

### 🇪🇸 Castellano

#### Novedades

- **Reescritura con Rust y Tauri 2:** la aplicación deja Electron y pasa a usar Rust como lenguaje del núcleo y Tauri 2 como framework sobre el webview nativo del sistema (WebView2 en Windows). El proyecto original en Electron fue creado por doxdk; esta versión Tauri/Rust está hecha por WaPeR.
- **Aplicación final “DeepSeek Desktop”:** se elimina la etapa de prototipo. Identificador/AUMID `com.waper.deepseek` y versión 1.5.0.
- **Windows:** instalador NSIS (`DeepSeek-1.5.0-Setup.exe`) y portable (`DeepSeek-1.5.0-Portable.exe`), con `SHA256SUMS.txt`.
- **Funciones mantenidas y portadas:** sesión persistente, estado de ventana, instancia única, bandeja del sistema con cierre a bandeja, menú contextual localizado, diálogo “Acerca de”, página de error localizada, descargas en la carpeta Descargas, enlaces externos en el navegador del sistema, ventanas de login restringidas a proveedores de autenticación y permisos restringidos.
- **Localización:** interfaz local en español si el sistema está en español; en inglés para el resto, mientras la web sigue el idioma del sistema.
- **Documentación:** README bilingüe actualizado para la versión Tauri/Rust, con SHA256 de los artefactos.

#### Notas

- **macOS y Linux:** pendientes de hacer; no hay builds para esos sistemas.
- Los ejecutables no están firmados; SmartScreen puede mostrar un aviso.
- Notas completas y hashes: [docs/releases/v1.5.0.md](docs/releases/v1.5.0.md).

### 🇬🇧 English

#### What's new

- **Rewritten with Rust and Tauri 2:** the application moves away from Electron and uses Rust for the core and Tauri 2 over the system's native webview (WebView2 on Windows). The original Electron project was created by doxdk; this Tauri/Rust version is made by WaPeR.
- **Final “DeepSeek Desktop” application:** the prototype stage is over. Identifier/AUMID `com.waper.deepseek` and version 1.5.0.
- **Windows:** NSIS installer (`DeepSeek-1.5.0-Setup.exe`) and portable build (`DeepSeek-1.5.0-Portable.exe`), with `SHA256SUMS.txt`.
- **Carried-over features:** persistent session, window state, single instance, system tray with close-to-tray, localized context menu, “About” dialog, localized error page, downloads to the Downloads folder, external links in the system browser, login windows restricted to authentication providers and restricted permissions.
- **Localization:** local interface in Spanish when the system is in Spanish; English otherwise, while the website follows the system language.
- **Documentation:** bilingual README updated for the Tauri/Rust version, with artifact SHA256 hashes.

#### Notes

- **macOS and Linux:** pending; there are no builds for those systems.
- The executables are unsigned; SmartScreen may show a warning.
- Full notes and hashes: [docs/releases/v1.5.0.md](docs/releases/v1.5.0.md).

---

## [1.1.1] — 2026-12-15

### 🇪🇸 Castellano

#### Novedades

- **Ventana persistente:** la aplicación recuerda el tamaño, la posición y si la ventana estaba maximizada. Al volver a abrirla se restaura ese estado; la primera vez usa 1280 × 800. Si la posición guardada ya no es visible (por ejemplo, tras desconectar un monitor), se abre en la posición predeterminada.
- **Menú contextual:** al hacer clic derecho en un campo de texto aparecen Cortar, Copiar, Pegar, Deshacer, Rehacer y Seleccionar todo; sobre texto seleccionado, Copiar; y sobre un enlace, la opción de abrirlo en el navegador. Antes no aparecía ningún menú porque Electron no lo incluye por defecto.

### 🇬🇧 English

#### What's new

- **Persistent window:** the app remembers the size, position and maximized state. Reopening it restores that state; the first launch uses 1280 × 800. If the saved position is no longer visible (for example, after disconnecting a monitor), it opens at the default position.
- **Context menu:** right-clicking a text field now shows Cut, Copy, Paste, Undo, Redo and Select All; on selected text, Copy; and on a link, the option to open it in the browser. Previously no menu appeared because Electron does not provide one by default.

---

## [1.1.0] — 2026-12-11

### 🇪🇸 Castellano

#### Novedades

- **Bandeja del sistema:** la aplicación puede seguir abierta en segundo plano. El menú de la bandeja permite mostrar, ocultar, recargar y salir.
- **Idioma automático:** se detecta el idioma del sistema. La interfaz local usa castellano si el sistema está en castellano; en caso contrario, usa inglés y anuncia el idioma del sistema a la web de DeepSeek.
- **Página de error localizada:** si no hay conexión, se muestra una página propia en castellano o inglés con opción de reintentar o abrir DeepSeek en el navegador.
- **Ventanas de inicio de sesión:** se permite el inicio de sesión con proveedores externos en ventanas aisladas y seguras.
- **Enlaces externos:** los enlaces ajenos a DeepSeek se abren en el navegador predeterminado.
- **Dos formatos de distribución para Windows:** instalador clásico (NSIS) y `.exe` portable sin instalación. La versión portable guarda sus datos en `%APPDATA%\deepseek-desktop`, igual que el instalador.
- **Empaquetado multiplataforma:** scripts y objetivos para Windows (NSIS y portable), macOS (DMG), Linux (AppImage, DEB y RPM).

#### Correcciones y mejoras

- **Persistencia:** se elimina el borrado de `localStorage` que se ejecutaba en cada carga y rompía la sesión y las preferencias.
- **Cierre correcto:** al cerrar la ventana con bandeja disponible, la app se oculta en lugar de quedar inaccesible; sin bandeja, se cierra de forma limpia.
- **Seguridad:** se activa el sandbox, se restringen navegaciones y permisos, se bloquean `webview` y se deshabilitan las herramientas de desarrollo en producción.
- **Instancia única:** se evita abrir varias copias de la aplicación.
- **Dependencias:** se actualizan Electron a 45.x y electron-builder a 26.x, reduciendo las vulnerabilidades conocidas.
- **Licencia:** se corrige la declaración de `ISC` a `MIT`, coherente con el archivo `LICENSE`.
- **Documentación:** README bilingüe, con castellano como idioma predeterminado.

#### Agradecimientos

- Ideas de la comunidad recogidas en los PR #17 y #20 del repositorio original.

### 🇬🇧 English

#### What's new

- **System tray:** the app can keep running in the background. The tray menu lets you show, hide, reload and quit.
- **Automatic language:** the system language is detected. The local interface uses Spanish when the system is in Spanish; otherwise it uses English and announces the system language to the DeepSeek website.
- **Localized error page:** when there is no connection, a local page is shown in Spanish or English with options to retry or open DeepSeek in the browser.
- **Login windows:** external provider sign-in is supported in isolated, secure windows.
- **External links:** links outside DeepSeek open in the default browser.
- **Two Windows distribution formats:** classic NSIS installer and a portable `.exe` with no installation. The portable build stores its data in `%APPDATA%\deepseek-desktop`, just like the installer.
- **Cross-platform packaging:** scripts and targets for Windows (NSIS and portable), macOS (DMG), Linux (AppImage, DEB and RPM).

#### Fixes and improvements

- **Persistence:** removed the `localStorage` clearing that ran on every load and broke the session and preferences.
- **Clean close:** when a tray is available, closing the window hides it instead of leaving it inaccessible; without a tray, the app closes cleanly.
- **Security:** enabled the sandbox, restricted navigations and permissions, blocked `webview`, and disabled developer tools in production.
- **Single instance:** prevents opening multiple copies of the application.
- **Dependencies:** updated Electron to 45.x and electron-builder to 26.x, reducing known vulnerabilities.
- **License:** corrected the `ISC` declaration to `MIT`, matching the `LICENSE` file.
- **Documentation:** bilingual README, with Spanish as the default language.

#### Acknowledgements

- Community ideas collected in PRs #17 and #20 of the original repository.

---

## [1.0.0] — 2025

### 🇪🇸 Castellano

- Versión inicial: ventana de escritorio para DeepSeek con almacenamiento local y cookies.

### 🇬🇧 English

- Initial release: desktop window for DeepSeek with local storage and cookies.
