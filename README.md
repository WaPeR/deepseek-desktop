# DeepSeek Desktop 🚀

**Español** | [English](README.en.md)

**DeepSeek Desktop** es una aplicación de escritorio no oficial para [DeepSeek](https://chat.deepseek.com/). La versión **1.5.0** está construida con **Rust** y **Tauri 2**: Rust es el lenguaje del núcleo de la aplicación y Tauri es el framework que muestra la web de DeepSeek en el webview nativo del sistema (WebView2 en Windows).

> **Origen del proyecto:** el proyecto original [doxdk/deepseek-desktop](https://github.com/doxdk/deepseek-desktop), hecho con Electron, fue creado por **doxdk** y se publica bajo licencia MIT. Esta versión 1.5.0, reescrita con Rust y Tauri, está mantenida por **WaPeR**.

**Estado de plataformas:**

- **Windows:** disponible (instalador y versión portable).
- **macOS y Linux:** pendientes de hacer; todavía no hay builds para estos sistemas.

---

## 🌟 **¿Por qué DeepSeek Desktop?**

DeepSeek es una herramienta muy potente, pero tenerla siempre en una pestaña del navegador no siempre es cómodo. Esta aplicación ofrece una ventana independiente, bandeja del sistema, sesión persistente y una base mucho más ligera que Electron, sin renunciar a la web oficial de DeepSeek.

---

## 🖥️ **Características**

- **Ligera y nativa:** Rust + Tauri 2 con el webview del sistema (WebView2 en Windows), en lugar de empaquetar un navegador completo.
- **Sesión persistente:** conserva el inicio de sesión y las preferencias entre reinicios.
- **Ventana persistente:** recuerda el tamaño, la posición y el estado maximizado; la primera vez abre a 1280 × 800.
- **Instancia única:** si se abre otra copia, se enfoca la ventana existente.
- **Dos formatos para Windows:** instalador y `.exe` portable sin instalación.
- **Bandeja del sistema:** la aplicación puede seguir abierta en segundo plano; el menú de la bandeja permite mostrar, ocultar, recargar, ver “Acerca de” y salir. Cerrar la ventana la oculta en la bandeja.
- **Idioma automático:** si el sistema está en castellano, la interfaz local aparece en castellano y la web en español; en cualquier otro idioma, la web sigue el idioma del sistema y los textos locales aparecen en inglés.
- **Enlaces externos seguros:** los enlaces ajenos a DeepSeek se abren en el navegador del sistema.
- **Ventanas emergentes de inicio de sesión:** solo se permiten las ventanas de proveedores de autenticación (Apple, Google, Microsoft y GitHub) dentro de la aplicación.
- **Menú contextual localizado:** clic derecho para deshacer, rehacer, cortar, copiar, pegar, seleccionar todo y abrir enlaces en el navegador.
- **Página de error localizada:** si falla la carga de DeepSeek, muestra una página propia con el código de error, botón para reintentar y opción de abrir DeepSeek en el navegador.
- **Permisos restringidos:** notificaciones y reproducción automática solo en DeepSeek y proveedores de autenticación; cámara y micrófono solo en DeepSeek; el resto se deniega.
- **Descargas:** los archivos descargados se guardan en la carpeta Descargas del sistema.
- **Acerca de:** diálogo localizado con referencia a WaPeR, al proyecto original de doxdk y a la versión instalada.

---

## 📥 **Instalación (Windows)**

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

### Compilar desde el código fuente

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

---

## 🛠️ **Requisitos del sistema**

- **Windows:** Windows 10 o posterior con WebView2 Runtime (incluido en Windows 11 y habitual en Windows 10 actualizado).
- **macOS y Linux:** pendientes de hacer; no hay requisitos ni builds publicados todavía.

---

## 🌐 **Idioma**

La aplicación detecta el idioma del sistema al arrancar:

- Si el sistema usa **castellano** (`es-*`), la interfaz local se muestra en castellano y la web de DeepSeek se abre en español.
- Si usa otro idioma, la interfaz local se muestra en **inglés** y la web de DeepSeek sigue el idioma del sistema.
- La web de DeepSeek mantiene su propio selector de idioma; si no se adapta automáticamente, puedes cambiarlo desde los ajustes de DeepSeek.

---

## 🔒 **Privacidad y seguridad**

- La aplicación **no recopila datos** ni incluye telemetría propia.
- Solo carga `https://chat.deepseek.com/` y los dominios necesarios para el inicio de sesión.
- Las ventanas nuevas que no son de autenticación se envían al navegador del sistema; las ventanas de login permitidas se restringen a los dominios de los proveedores.
- Los permisos del navegador se limitan a los dominios de DeepSeek y de los proveedores de autenticación.
- Las herramientas de desarrollo se desactivan en las compilaciones de producción.
- El identificador de la aplicación en Windows (AUMID) es `com.waper.deepseek`.

> **Aviso:** esta es una aplicación no oficial y no está afiliada a DeepSeek. El uso de DeepSeek está sujeto a sus propios términos y condiciones.

---

## 🔐 **Verificación de descargas (SHA256)**

Cada release incluye un archivo `SHA256SUMS.txt`. Para la versión **1.5.0**:

```text
d6018207a0e490a2f7a995bea781586605841a66018dea3ed91b9a15db3968d3  DeepSeek-1.5.0-Setup.exe
6c2475cc53cc4236d0a8a4042c260c5fde85ccdbd7af2386a58792ebb43729ef  DeepSeek-1.5.0-Portable.exe
```

En Windows puedes comprobarlos con PowerShell:

```powershell
Get-FileHash .\DeepSeek-1.5.0-Setup.exe -Algorithm SHA256
Get-FileHash .\DeepSeek-1.5.0-Portable.exe -Algorithm SHA256
```

---

## 📝 **Novedades y releases**

Las notas de cada versión se publican en [CHANGELOG.md](CHANGELOG.md). Las notas completas de la 1.5.0 están en [docs/releases/v1.5.0.md](docs/releases/v1.5.0.md).

Cada release de Windows incluye:

- `DeepSeek-1.5.0-Setup.exe` — instalador NSIS para Windows.
- `DeepSeek-1.5.0-Portable.exe` — versión portable sin instalación.
- `SHA256SUMS.txt` — hashes SHA256 de los ejecutables.

---

## 🙏 **Agradecimientos**

Gracias a [doxdk](https://github.com/doxdk) y a **La Cantera Studios** por el proyecto original en Electron, y a todas las personas que han contribuido con ideas, pruebas y correcciones.

---

## 📜 **Licencia**

Este proyecto se distribuye bajo la **licencia MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.

---

Versión Tauri/Rust hecha por **WaPeR**, basada en el proyecto original de **doxdk**.
