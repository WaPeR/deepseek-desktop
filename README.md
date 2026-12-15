# DeepSeek Desktop 🚀

**Español** | [English](README.en.md)

**DeepSeek Desktop** es una aplicación de escritorio no oficial y multiplataforma que lleva [DeepSeek](https://chat.deepseek.com/) directamente a tu ordenador. Está pensada para ser sencilla y cómoda: abre DeepSeek en una ventana nativa, mantiene la sesión iniciada y se adapta al idioma de tu sistema.

> Proyecto basado en [doxdk/deepseek-desktop](https://github.com/doxdk/deepseek-desktop), publicado bajo licencia MIT.

---

## 🌟 **¿Por qué DeepSeek Desktop?**

DeepSeek es una herramienta muy potente, pero tenerla siempre en una pestaña del navegador no es lo más cómodo. Esta aplicación ofrece una ventana independiente, una bandeja del sistema y un arranque más rápido, sin renunciar a la web oficial de DeepSeek.

---

## 🖥️ **Características**

- **Experiencia nativa:** accede a DeepSeek desde una ventana de escritorio, sin pestañas del navegador.
- **Sesión persistente:** conserva el inicio de sesión y las preferencias entre reinicios.
- **Ventana persistente:** recuerda el tamaño, la posición y el estado maximizado; la primera vez abre a 1280 × 800.
- **Multiplataforma:** Windows, macOS y Linux.
- **Dos formatos para Windows:** instalador clásico y `.exe` portable sin instalación.
- **Bandeja del sistema:** la aplicación puede seguir abierta en segundo plano; usa el icono de la bandeja para mostrarla, ocultarla o salir.
- **Idioma automático:** si el sistema está en castellano, la interfaz local aparece en castellano; en caso contrario, se usa el idioma del sistema para la web y el inglés para los textos locales.
- **Enlaces externos seguros:** los enlaces que no pertenecen a DeepSeek se abren en el navegador predeterminado.
- **Menú contextual:** clic derecho para cortar, copiar, pegar y seleccionar texto, además de abrir enlaces en el navegador.
- **Ventanas emergentes de inicio de sesión:** permite completar el inicio de sesión con proveedores externos (Google, Apple, etc.) en una ventana segura.
- **Logo oficial:** conserva la identidad visual de DeepSeek.

---

## 📥 **Instalación**

Cada release incluye un **instalador** y una **versión portable** para Windows. Elige la que prefieras.

### Opción 1: Instalador (recomendado para uso habitual)

1. Descarga `DeepSeek Setup 1.1.1.exe` desde la página de [Releases](https://github.com/WaPeR/deepseek-desktop/releases/latest).
2. Ejecuta el archivo y sigue el asistente.
3. Abre **DeepSeek Desktop** desde el menú Inicio o el acceso directo del escritorio.

El instalador crea los accesos directos y permite desinstalar la aplicación desde “Aplicaciones instaladas”.

### Opción 2: Versión portable (sin instalación)

1. Descarga `DeepSeek-1.1.1-Portable.exe`.
2. Guárdalo en la carpeta o unidad USB que quieras y ejecútalo directamente.

La versión portable no instala nada ni crea entradas en el registro. Ten en cuenta que:

- Es un único `.exe` autoextraíble: al arrancar se descomprime en `%TEMP%`, por lo que el primer inicio puede tardar algo más.
- Los datos y la sesión se guardan en `%APPDATA%\deepseek-desktop`, igual que en el instalador. No necesita permisos de administrador.
- No tiene actualización automática: para actualizar, descarga la nueva versión.
- SmartScreen puede mostrar un aviso porque el archivo no está firmado.

### Opción 3: macOS y Linux

- **macOS:** descarga el `.dmg`.
- **Linux:** descarga `.AppImage`, `.deb` o `.rpm`.

### Opción 4: Compilar desde el código fuente

1. Clona el repositorio:
   ```bash
   git clone https://github.com/WaPeR/deepseek-desktop.git
   ```
2. Entra en el directorio:
   ```bash
   cd deepseek-desktop
   ```
3. Instala las dependencias:
   ```bash
   npm install
   ```
4. Compila para tu plataforma:
   ```bash
   npm run build
   ```
   También puedes compilar un formato concreto:
   ```bash
   npm run build:win       # Windows: instalador + portable
   npm run build:portable  # Solo el .exe portable de Windows
   npm run build:mac       # macOS (.dmg)
   npm run build:deb       # Debian/Ubuntu (.deb)
   npm run build:rpm       # Fedora/RHEL (.rpm)
   npm run build:appimage  # AppImage portátil
   ```
   Los instaladores se generan en la carpeta `dist/`.

5. Para ejecutar la aplicación en modo desarrollo:
   ```bash
   npm start
   ```

---

## 🛠️ **Requisitos del sistema**

- **Windows:** Windows 10 o posterior.
- **macOS:** macOS 10.13 o posterior.
- **Linux:** cualquier distribución moderna compatible con AppImage, `.deb` o `.rpm`.

---

## 🌐 **Idioma**

La aplicación detecta el idioma del sistema al arrancar:

- Si el sistema usa **castellano** (`es-*`), la interfaz local se muestra en castellano.
- Si usa otro idioma, la interfaz local se muestra en **inglés** y la web de DeepSeek recibe el idioma del sistema (`Accept-Language`) para que pueda adaptarse.
- La web de DeepSeek mantiene su propio selector de idioma; si no se adapta automáticamente, puedes cambiarlo desde los ajustes de DeepSeek.

---

## 🔒 **Privacidad y seguridad**

- La aplicación **no recopila datos** ni incluye telemetría propia.
- Solo carga `https://chat.deepseek.com/` y los dominios necesarios para el inicio de sesión.
- Las ventanas nuevas se abren con aislamiento de contexto y sin integración de Node.js.
- Los enlaces externos se abren en el navegador del sistema, no dentro de la aplicación.
- Los permisos del navegador (notificaciones, micrófono, etc.) se limitan a los dominios de DeepSeek.

> **Aviso:** esta es una aplicación no oficial y no está afiliada a DeepSeek. El uso de DeepSeek está sujeto a sus propios términos y condiciones.

---

## 🧰 **Solución de problemas (Linux)**

### Error de sandbox en AppImage

Si aparece un error como `FATAL:setuid_sandbox_host.cc` o `The SUID sandbox helper binary was found, but is not configured correctly`, suele ocurrir en sistemas con namespaces de usuario restringidos (por ejemplo, Ubuntu 24.04+).

**Soluciones:**

1. Ejecuta la AppImage con `--no-sandbox`:
   ```bash
   ./DeepSeek-1.1.1.AppImage --no-sandbox
   ```
2. Usa el paquete `.deb` (recomendado):
   ```bash
   sudo dpkg -i DeepSeek_1.1.1_amd64.deb
   ```
3. Habilita los namespaces de usuario no privilegiados:
   ```bash
   sudo sysctl -w kernel.unprivileged_userns_clone=1
   ```

---

## 📝 **Novedades y releases**

Las notas de cada versión se publican en [CHANGELOG.md](CHANGELOG.md), **primero en castellano y después en inglés**. En GitHub, el inglés se muestra dentro de un desplegable `<details>` para que la release quede limpia y el castellano sea lo primero que se ve.

Al crear una release, usa la plantilla [.github/RELEASE_NOTES_TEMPLATE.md](.github/RELEASE_NOTES_TEMPLATE.md) para mantener el mismo formato bilingüe.

Cada release de Windows incluye:

- `DeepSeek Setup X.Y.Z.exe` — instalador NSIS.
- `DeepSeek-X.Y.Z-Portable.exe` — versión portable sin instalación.

---

## 🙏 **Agradecimientos**

Gracias a [doxdk](https://github.com/doxdk) y a **La Cantera Studios** por el proyecto original, y a todas las personas que han contribuido con ideas, pruebas y correcciones.

---

## 📜 **Licencia**

Este proyecto se distribuye bajo la **licencia MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.

---

Hecho con ❤️ por **doxdk & La Cantera Studios**, con mejoras de la comunidad.
