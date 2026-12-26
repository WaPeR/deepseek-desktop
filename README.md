<p align="center">
  <img src="src-tauri/icons/icon.png" alt="Icono de DeepSeek Desktop" width="96" height="96">
</p>

<h1 align="center">DeepSeek Desktop</h1>

<p align="center"><strong>DeepSeek en una ventana propia, ligera y nativa con Rust + Tauri 2.</strong></p>

<p align="center">
  <a href="https://github.com/WaPeR/deepseek-desktop/releases/latest"><img src="https://img.shields.io/github/v/release/WaPeR/deepseek-desktop?color=7b5cff&amp;label=release" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2ee6a8" alt="Licencia: MIT"></a>
  <a href="#requisitos"><img src="https://img.shields.io/badge/platform-Windows-0078d4" alt="Plataforma: Windows"></a>
  <a href="#desarrollo"><img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri%202-dea584?logo=rust&amp;logoColor=white" alt="Hecho con Rust + Tauri 2"></a>
</p>

<p align="center"><strong>Español</strong> · <a href="README.en.md">English</a></p>

## Capturas

<p align="center">
  <img src="docs/screenshot.png" width="82%" alt="DeepSeek Desktop 1.5.0 mostrando la pantalla de inicio de sesión de DeepSeek">
</p>

<p align="center"><em>Inicio de sesión de DeepSeek en la ventana propia de la aplicación (Windows).</em></p>

## Qué es

**DeepSeek Desktop** es una aplicación de escritorio no oficial para [DeepSeek](https://chat.deepseek.com/). La versión **1.5.0** está construida con **Rust** y **Tauri 2**: Rust es el lenguaje del núcleo de la aplicación y Tauri es el framework que muestra la web de DeepSeek en el webview nativo del sistema (WebView2 en Windows).

DeepSeek es una herramienta muy potente, pero tenerla siempre en una pestaña del navegador no siempre es cómodo. Esta aplicación ofrece una ventana independiente, bandeja del sistema, sesión persistente y una base mucho más ligera que Electron, sin renunciar a la web oficial de DeepSeek.

> **Origen del proyecto:** el proyecto original [doxdk/deepseek-desktop](https://github.com/doxdk/deepseek-desktop), hecho con Electron, fue creado por **doxdk** y se publica bajo licencia MIT. Esta versión 1.5.0, reescrita con Rust y Tauri, está mantenida por **WaPeR**.

> **Aviso:** esta es una aplicación no oficial y no está afiliada a DeepSeek. El uso de DeepSeek está sujeto a sus propios términos y condiciones.

## Características

- **Ligera y nativa:** Rust + Tauri 2 con el webview del sistema (WebView2 en Windows), en lugar de empaquetar un navegador completo.
- **Sesión persistente:** conserva el inicio de sesión y las preferencias entre reinicios.
- **Ventana persistente:** recuerda el tamaño, la posición y el estado maximizado; la primera vez abre a 1280 × 800.
- **Instancia única:** si se abre otra copia, se enfoca la ventana existente.
- **Dos formatos para Windows:** instalador y `.exe` portable sin instalación.
- **Bandeja del sistema:** la aplicación puede seguir abierta en segundo plano; el menú de la bandeja permite mostrar, ocultar, recargar, ver “Acerca de” y salir. Cerrar la ventana la oculta en la bandeja.
- **Idioma automático:** si el sistema está en castellano, la interfaz local aparece en castellano y la web en español; en cualquier otro idioma, la web sigue el idioma del sistema y los textos locales aparecen en inglés.
- **Enlaces externos seguros:** los enlaces ajenos a DeepSeek se abren en el navegador del sistema.
- **Ventanas emergentes de inicio de sesión:** solo se permiten las ventanas de proveedores de autenticación (Apple y Google) dentro de la aplicación; los enlaces a GitHub y otros sitios se abren en el navegador del sistema.
- **Menú contextual localizado:** clic derecho para deshacer, rehacer, cortar, copiar, pegar, seleccionar todo y abrir enlaces en el navegador.
- **Página de error localizada:** si falla la carga de DeepSeek, muestra una página propia con el código de error, botón para reintentar y opción de abrir DeepSeek en el navegador.
- **Permisos restringidos:** notificaciones y reproducción automática solo en DeepSeek y proveedores de autenticación; cámara y micrófono solo en DeepSeek; el resto se deniega.
- **Descargas:** los archivos descargados se guardan en la carpeta Descargas del sistema.

## Requisitos

- **Windows:** Windows 10 o posterior con WebView2 Runtime (incluido en Windows 11 y habitual en Windows 10 actualizado).
- **macOS y Linux:** pendientes de hacer; no hay requisitos ni builds publicados todavía.

## Instalación

Cada release incluye un **instalador** y una **versión portable** para Windows. Elige la que prefieras.

### Opción 1: Instalador (recomendado para uso habitual)

1. Descarga `DeepSeek-1.5.0-Setup.exe` desde la página de [Releases](https://github.com/WaPeR/deepseek-desktop/releases/latest).
2. Ejecuta el archivo y sigue el asistente.
3. Abre **DeepSeek Desktop** desde el menú Inicio o el acceso directo del escritorio.

El instalador instala por usuario en `%LOCALAPPDATA%\DeepSeek Desktop`, crea los accesos directos y permite desinstalar la aplicación desde “Aplicaciones instaladas”. El idioma del instalador se adapta al del sistema (español o inglés).

### Opción 2: Versión portable (sin instalación)

1. Descarga `DeepSeek-1.5.0-Portable.exe`.
2. Guárdalo en la carpeta o unidad USB que quieras y ejecútalo directamente.

La versión portable no instala nada ni crea entradas en el registro. Ten en cuenta que:

- Es un único `.exe` portable que no requiere permisos de administrador.
- Necesita **WebView2 Runtime** (incluido de serie en Windows 11 y en la mayoría de equipos con Windows 10; el instalador se encarga de comprobarlo/instalarlo si falta).
- Los datos y la sesión se guardan en `%LOCALAPPDATA%\com.waper.deepseek` y `%APPDATA%\com.waper.deepseek`, igual que en el instalador.
- No tiene actualización automática: para actualizar, descarga la nueva versión.
- SmartScreen puede mostrar un aviso porque los ejecutables no están firmados.

### macOS y Linux

Todavía **no existen builds** para macOS ni Linux. Están pendientes de hacer en el futuro; la aplicación está pensada para poder portarse a esos sistemas con Tauri, pero de momento solo se ha probado y empaquetado para Windows.

### Verificación de descargas (SHA256)

Cada release incluye un archivo `SHA256SUMS.txt`. Para la versión **1.5.0**:

```text
0bb43cafbc5902cb691e4c52bbd03e021d3a6f6306b6b01659db1762b490a29b  DeepSeek-1.5.0-Setup.exe
c3c625f299cba8df57d9912929da22fe972e7b8f82095c699bcde728dcb0a8a6  DeepSeek-1.5.0-Portable.exe
```

En Windows puedes comprobarlos con PowerShell:

```powershell
Get-FileHash .\DeepSeek-1.5.0-Setup.exe -Algorithm SHA256
Get-FileHash .\DeepSeek-1.5.0-Portable.exe -Algorithm SHA256
```

## Uso

- Al abrir la aplicación se carga la web oficial de DeepSeek en una ventana propia; inicia sesión con tu cuenta como lo harías en el navegador (incluidos Google y Apple).
- **Cerrar la ventana** no cierra la aplicación: la oculta en la bandeja del sistema.
- El menú de la bandeja permite **Mostrar DeepSeek**, **Ocultar DeepSeek**, **Recargar DeepSeek**, **Acerca de DeepSeek Desktop** y **Salir de DeepSeek**.
- El **clic derecho** dentro de la ventana abre el menú contextual localizado (deshacer, rehacer, cortar, copiar, pegar, seleccionar todo y abrir enlaces en el navegador).
- El **idioma** se detecta automáticamente al arrancar: castellano si el sistema usa `es-*`; inglés en cualquier otro caso. La web de DeepSeek mantiene su propio selector de idioma; si no se adapta automáticamente, puedes cambiarlo desde los ajustes de DeepSeek.

## Privacidad y seguridad

- La aplicación **no recopila datos** ni incluye telemetría propia.
- Solo carga `https://chat.deepseek.com/` y los dominios necesarios para el inicio de sesión.
- Las ventanas nuevas que no son de autenticación se envían al navegador del sistema; las ventanas de login permitidas se restringen a los dominios de los proveedores.
- Los permisos del navegador se limitan a los dominios de DeepSeek y de los proveedores de autenticación.
- Las herramientas de desarrollo se desactivan en las compilaciones de producción.
- El identificador de la aplicación en Windows (AUMID) es `com.waper.deepseek`.

## Desarrollo

### Compilar desde fuente

Requisitos: Rust estable (MSVC en Windows), WebView2 Runtime y, opcionalmente, Node.js para usar la CLI de Tauri mediante `npx`.

1. Clona el repositorio:
   ```bash
   git clone https://github.com/WaPeR/deepseek-desktop.git
   ```
2. Entra en la carpeta del proyecto Tauri (donde está `src-tauri`):
   ```bash
   cd src-tauri
   ```
3. Ejecuta en modo desarrollo:
   ```bash
   cargo run
   ```
4. Genera la versión release y el instalador NSIS:
   ```bash
   npx --yes @tauri-apps/cli@2 build
   ```
   Los artefactos se generan en `target/release/deepseek-desktop.exe` y `target/release/bundle/nsis/`.

## Notas

- **Estado de plataformas:** Windows disponible (instalador y versión portable); macOS y Linux pendientes de hacer, todavía sin builds.
- **Novedades y releases:** las notas de cada versión se publican en [CHANGELOG.md](CHANGELOG.md); las notas completas de la 1.5.0 están en [docs/releases/v1.5.0.md](docs/releases/v1.5.0.md). Cada release de Windows incluye `DeepSeek-1.5.0-Setup.exe`, `DeepSeek-1.5.0-Portable.exe` y `SHA256SUMS.txt`.
- **Sin actualización automática:** para actualizar, descarga la nueva versión.

## Créditos

- Proyecto original en Electron: [doxdk](https://github.com/doxdk) y **La Cantera Studios**.
- Versión Tauri/Rust: **WaPeR**.
- Gracias también a todas las personas que han contribuido con ideas, pruebas y correcciones.

## Licencia

Este proyecto se distribuye bajo la **licencia MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
