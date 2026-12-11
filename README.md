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
- **Multiplataforma:** Windows, macOS y Linux.
- **Bandeja del sistema:** la aplicación puede seguir abierta en segundo plano; usa el icono de la bandeja para mostrarla, ocultarla o salir.
- **Idioma automático:** si el sistema está en castellano, la interfaz local aparece en castellano; en caso contrario, se usa el idioma del sistema para la web y el inglés para los textos locales.
- **Enlaces externos seguros:** los enlaces que no pertenecen a DeepSeek se abren en el navegador predeterminado.
- **Ventanas emergentes de inicio de sesión:** permite completar el inicio de sesión con proveedores externos (Google, Apple, etc.) en una ventana segura.
- **Logo oficial:** conserva la identidad visual de DeepSeek.

---

## 📥 **Instalación**

### Opción 1: Descargar el instalador (recomendado)

Entra en la página de [Releases](https://github.com/WaPeR/deepseek-desktop/releases/latest) y descarga el paquete correspondiente a tu sistema:

- **Windows:** `.exe` (NSIS)
- **macOS:** `.dmg`
- **Linux:** `.AppImage`, `.deb` o `.rpm`

### Opción 2: Compilar desde el código fuente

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
   npm run build:win       # Windows (.exe)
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
   ./DeepSeek-1.1.0.AppImage --no-sandbox
   ```
2. Usa el paquete `.deb` (recomendado):
   ```bash
   sudo dpkg -i DeepSeek_1.1.0_amd64.deb
   ```
3. Habilita los namespaces de usuario no privilegiados:
   ```bash
   sudo sysctl -w kernel.unprivileged_userns_clone=1
   ```

---

## 📝 **Novedades y releases**

Las notas de cada versión se publican en [CHANGELOG.md](CHANGELOG.md), **primero en castellano y después en inglés**. Al crear una release, usa la plantilla [.github/RELEASE_NOTES_TEMPLATE.md](.github/RELEASE_NOTES_TEMPLATE.md) para mantener el mismo formato bilingüe.

---

## 🙏 **Agradecimientos**

Gracias a [doxdk](https://github.com/doxdk) y a **La Cantera Studios** por el proyecto original, y a todas las personas que han contribuido con ideas, pruebas y correcciones.

---

## 📜 **Licencia**

Este proyecto se distribuye bajo la **licencia MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.

---

Hecho con ❤️ por **doxdk & La Cantera Studios**, con mejoras de la comunidad.
