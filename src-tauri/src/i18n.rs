#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    /// La interfaz local sigue el idioma del sistema: espanol si el SO esta en
    /// espanol; en cualquier otro caso ingles. La web mantiene su propio idioma
    /// segun el webview del sistema.
    pub fn detect() -> Self {
        let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string());
        let normalized = locale.replace('_', "-").to_ascii_lowercase();
        if normalized.starts_with("es") {
            Self::Es
        } else {
            Self::En
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Self::Es => &ES,
            Self::En => &EN,
        }
    }
}

pub struct Strings {
    pub app_name: &'static str,
    pub show: &'static str,
    pub hide: &'static str,
    pub reload: &'static str,
    pub about: &'static str,
    pub quit: &'static str,
    pub about_title: &'static str,
    pub about_detail: &'static str,
    pub tray_unavailable: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub cut: &'static str,
    pub copy: &'static str,
    pub paste: &'static str,
    pub select_all: &'static str,
    pub open_link: &'static str,
}

pub static ES: Strings = Strings {
    app_name: "DeepSeek Desktop",
    show: "Mostrar DeepSeek",
    hide: "Ocultar DeepSeek",
    reload: "Recargar DeepSeek",
    about: "Acerca de DeepSeek Desktop",
    quit: "Salir de DeepSeek",
    about_title: "Acerca de",
    about_detail: "Aplicación de escritorio no oficial para DeepSeek.\n\nVersión Tauri/Rust creada por WaPeR, basada en el proyecto original de doxdk (licencia MIT).\nVersión {version}",
    tray_unavailable: "La bandeja del sistema no está disponible en este entorno.",
    undo: "Deshacer",
    redo: "Rehacer",
    cut: "Cortar",
    copy: "Copiar",
    paste: "Pegar",
    select_all: "Seleccionar todo",
    open_link: "Abrir enlace en el navegador",
};

pub static EN: Strings = Strings {
    app_name: "DeepSeek Desktop",
    show: "Show DeepSeek",
    hide: "Hide DeepSeek",
    reload: "Reload DeepSeek",
    about: "About DeepSeek Desktop",
    quit: "Quit DeepSeek",
    about_title: "About",
    about_detail: "Unofficial desktop application for DeepSeek.\n\nTauri/Rust version by WaPeR, based on the original project by doxdk (MIT license).\nVersion {version}",
    tray_unavailable: "The system tray is not available in this environment.",
    undo: "Undo",
    redo: "Redo",
    cut: "Cut",
    copy: "Copy",
    paste: "Paste",
    select_all: "Select All",
    open_link: "Open link in browser",
};
