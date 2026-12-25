#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod window_state;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_opener::OpenerExt;

static AUTH_WINDOW_COUNTER: AtomicU64 = AtomicU64::new(0);

const APP_USER_MODEL_ID: &str = "com.waper.deepseek";
const APP_NAME: &str = "DeepSeek Desktop";
const HOME_URL: &str = "https://chat.deepseek.com/";
const EXTERNAL_LINK_HOST: &str = "deepseek-desktop-external.invalid";
const AUTH_HOSTS: &[&str] = &[
    "accounts.google.com",
    "appleid.apple.com",
    "idmsa.apple.com",
    "login.live.com",
    "login.microsoftonline.com",
    "github.com",
];

struct AppState {
    lang: i18n::Lang,
    quitting: AtomicBool,
    tray_available: AtomicBool,
    showing_error_page: AtomicBool,
    normal_bounds: Mutex<Option<window_state::Bounds>>,
    pending_link: Mutex<Option<String>>,
}

const LOAD_ERROR_CHECK_SCRIPT: &str = r#"
(function () {
  function report() {
    try {
      if (location.protocol !== 'chrome-error:') return;
      if (!document.body) {
        setTimeout(report, 150);
        return;
      }
      var text = document.body.innerText || '';
      var match = text.match(/ERR_[A-Z0-9_]+/);
      var code = match ? match[0] : '';
      location.href = 'https://deepseek-desktop-external.invalid/load-error?code=' + encodeURIComponent(code);
    } catch (error) {}
  }
  report();
})();
"#;

// DeepSeek crea enlaces target="_blank" y los pulsa por codigo; WebView2 a
// veces bloquea esa ventana emergente sintetica. Los interceptamos en captura
// y navegamos a una URL centinela que Rust convierte en apertura en el
// navegador del sistema. Los enlaces de autenticacion se dejan pasar.
const EXTERNAL_LINKS_SCRIPT: &str = r#"
(function () {
  var AUTH_HOSTS = [
    'accounts.google.com',
    'appleid.apple.com',
    'idmsa.apple.com',
    'login.live.com',
    'login.microsoftonline.com',
    'github.com'
  ];
  var SENTINEL = 'https://deepseek-desktop-external.invalid/open?url=';

  function matches(host, allowed) {
    return host === allowed || host.endsWith('.' + allowed);
  }

  function isAuthHost(host) {
    host = String(host || '').toLowerCase();
    return AUTH_HOSTS.some(function (allowed) { return matches(host, allowed); });
  }

  function openExternally(url) {
    window.location.href = SENTINEL + encodeURIComponent(url.href);
  }

  document.addEventListener('click', function (event) {
    var target = event.target;
    if (!target || typeof target.closest !== 'function') return;
    var anchor = target.closest('a[href]');
    if (!anchor || anchor.hasAttribute('download')) return;

    var raw = anchor.getAttribute('href') || '';
    if (!raw || raw.charAt(0) === '#') return;

    var url;
    try {
      url = new URL(anchor.href, document.baseURI);
    } catch (error) {
      return;
    }
    if (url.protocol !== 'http:' && url.protocol !== 'https:') return;

    var targetAttr = (anchor.getAttribute('target') || '').toLowerCase();
    var opensNewWindow = targetAttr === '_blank' ||
      (targetAttr !== '' && targetAttr !== '_self' && targetAttr !== '_top' && targetAttr !== '_parent');
    if (!opensNewWindow) return;
    if (isAuthHost(url.hostname)) return;

    event.preventDefault();
    event.stopImmediatePropagation();
    openExternally(url);
  }, true);
})();
"#;

const CONTEXT_MENU_SCRIPT: &str = r#"
(function () {
  function isEditableTarget(target) {
    if (!target || typeof target.closest !== 'function') return false;
    var element = target.closest('input, textarea, [contenteditable=""], [contenteditable="true"], [contenteditable="plaintext-only"]');
    if (!element) return false;
    if (element.tagName === 'INPUT') {
      var type = String(element.getAttribute('type') || 'text').toLowerCase();
      return ['text', 'search', 'url', 'tel', 'email', 'password', 'number'].indexOf(type) !== -1;
    }
    if (element.tagName === 'TEXTAREA') {
      return !element.disabled && !element.readOnly;
    }
    return element.isContentEditable;
  }

  function findLink(target) {
    if (!target || typeof target.closest !== 'function') return '';
    var anchor = target.closest('a[href]');
    if (!anchor) return '';
    try {
      return new URL(anchor.href, document.baseURI).href;
    } catch (error) {
      return '';
    }
  }

  document.addEventListener('contextmenu', function (event) {
    var target = event.target;
    var selection = '';
    try {
      selection = String(window.getSelection ? window.getSelection().toString() : '');
    } catch (error) {}

    var editable = isEditableTarget(target);
    var linkUrl = findLink(target);
    event.preventDefault();

    if (!editable && !selection.trim() && !linkUrl) return;

    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') return;
    internals.invoke('show_context_menu', {
      params: {
        isEditable: editable,
        hasSelection: selection.trim().length > 0,
        linkUrl: linkUrl || null
      }
    }).catch(function () {});
  }, true);
})();
"#;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextMenuParams {
    #[serde(default)]
    is_editable: bool,
    #[serde(default)]
    has_selection: bool,
    #[serde(default)]
    link_url: Option<String>,
}

#[tauri::command]
fn show_context_menu(window: WebviewWindow, params: ContextMenuParams) -> Result<(), String> {
    let app = window.app_handle();
    let state = app.state::<AppState>();
    let s = state.lang.strings();

    let link_url = params
        .link_url
        .as_deref()
        .and_then(|raw| tauri::Url::parse(raw).ok())
        .filter(is_web_url);

    if let Ok(mut pending) = state.pending_link.lock() {
        *pending = link_url.as_ref().map(|url| url.to_string());
    }

    let has_link = link_url.is_some();
    let has_selection = params.has_selection && !params.is_editable;
    if !params.is_editable && !has_selection && !has_link {
        return Ok(());
    }

    let mut builder = MenuBuilder::new(&window);
    if params.is_editable {
        let undo = PredefinedMenuItem::undo(&window, Some(s.undo)).map_err(|e| e.to_string())?;
        let redo = PredefinedMenuItem::redo(&window, Some(s.redo)).map_err(|e| e.to_string())?;
        let cut = PredefinedMenuItem::cut(&window, Some(s.cut)).map_err(|e| e.to_string())?;
        let copy = PredefinedMenuItem::copy(&window, Some(s.copy)).map_err(|e| e.to_string())?;
        let paste =
            PredefinedMenuItem::paste(&window, Some(s.paste)).map_err(|e| e.to_string())?;
        let select_all = PredefinedMenuItem::select_all(&window, Some(s.select_all))
            .map_err(|e| e.to_string())?;
        builder = builder
            .item(&undo)
            .item(&redo)
            .separator()
            .item(&cut)
            .item(&copy)
            .item(&paste)
            .item(&select_all);
    } else if has_selection {
        let copy = PredefinedMenuItem::copy(&window, Some(s.copy)).map_err(|e| e.to_string())?;
        let select_all = PredefinedMenuItem::select_all(&window, Some(s.select_all))
            .map_err(|e| e.to_string())?;
        builder = builder.item(&copy).separator().item(&select_all);
    }

    if has_link {
        if params.is_editable || has_selection {
            builder = builder.separator();
        }
        let open_link = MenuItemBuilder::with_id("context-open-link", s.open_link)
            .build(&window)
            .map_err(|e| e.to_string())?;
        builder = builder.item(&open_link);
    }

    let menu = builder.build().map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

fn host_matches(host: &str, allowed: &str) -> bool {
    host == allowed
        || host
            .strip_suffix(allowed)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

fn is_deepseek_url(url: &tauri::Url) -> bool {
    if url.scheme() != "https" {
        return false;
    }
    url.host_str()
        .is_some_and(|host| host_matches(&host.to_ascii_lowercase(), "deepseek.com"))
}

fn is_auth_url(url: &tauri::Url) -> bool {
    if url.scheme() != "https" {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    AUTH_HOSTS.iter().any(|allowed| host_matches(&host, allowed))
}

fn is_local_error_url(url: &tauri::Url) -> bool {
    if url.path() != "/error.html" {
        return false;
    }
    if url.scheme() == "tauri" && url.host_str() == Some("localhost") {
        return true;
    }
    matches!(url.scheme(), "http" | "https") && url.host_str() == Some("tauri.localhost")
}

fn is_allowed_app_url(url: &tauri::Url) -> bool {
    is_deepseek_url(url) || is_auth_url(url) || is_local_error_url(url)
}

fn is_web_url(url: &tauri::Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

fn external_sentinel_url(url: &tauri::Url) -> Option<tauri::Url> {
    if url.scheme() != "https" || url.host_str() != Some(EXTERNAL_LINK_HOST) || url.path() != "/open"
    {
        return None;
    }
    let raw = url
        .query_pairs()
        .find(|(key, _)| key == "url")
        .map(|(_, value)| value.into_owned())?;
    let parsed = tauri::Url::parse(&raw).ok()?;
    is_web_url(&parsed).then_some(parsed)
}

fn load_error_sentinel_code(url: &tauri::Url) -> Option<String> {
    if url.scheme() != "https"
        || url.host_str() != Some(EXTERNAL_LINK_HOST)
        || url.path() != "/load-error"
    {
        return None;
    }
    Some(
        url.query_pairs()
            .find(|(key, _)| key == "code")
            .map(|(_, value)| value.into_owned())
            .unwrap_or_default(),
    )
}

fn show_error_page(app: &AppHandle, code: &str) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let state = app.state::<AppState>();
    if state.showing_error_page.swap(true, Ordering::SeqCst) {
        return;
    }

    let lang = match state.lang {
        i18n::Lang::Es => "es",
        i18n::Lang::En => "en",
    };
    let base = if cfg!(windows) {
        "http://tauri.localhost/error.html"
    } else {
        "tauri://localhost/error.html"
    };
    let Ok(mut url) = tauri::Url::parse(base) else {
        return;
    };
    url.query_pairs_mut()
        .append_pair("lang", lang)
        .append_pair("code", code);
    eprintln!("[deepseek-desktop] mostrando pagina de error: {url}");
    if let Err(error) = window.navigate(url) {
        eprintln!("[deepseek-desktop] no se pudo mostrar la pagina de error: {error}");
    }
}

fn open_external(app: &AppHandle, url: &tauri::Url) {
    if !is_web_url(url) {
        return;
    }

    if let Err(error) = app
        .opener()
        .open_url(url.as_str().to_string(), None::<&str>)
    {
        eprintln!("[deepseek-desktop] no se pudo abrir el enlace externo ({url}): {error}");
    }
}

fn allow_navigation_or_open_external(app: &AppHandle, url: &tauri::Url) -> bool {
    if let Some(code) = load_error_sentinel_code(url) {
        eprintln!("[deepseek-desktop] error de carga detectado: {code}");
        let app_for_error = app.clone();
        let _ = app.run_on_main_thread(move || show_error_page(&app_for_error, &code));
        return false;
    }

    if let Some(external) = external_sentinel_url(url) {
        eprintln!("[deepseek-desktop] enlace externo enviado al navegador: {external}");
        open_external(app, &external);
        return false;
    }

    if is_allowed_app_url(url) {
        return true;
    }

    if is_web_url(url) {
        eprintln!("[deepseek-desktop] navegacion externa enviada al navegador: {url}");
        open_external(app, url);
    }
    false
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_minimized().unwrap_or(false) {
            let _ = window.unminimize();
        }
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        window_state::save_now(app, &window);
        let _ = window.hide();
    }
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            hide_main_window(app);
        } else {
            show_main_window(app);
        }
    }
}

fn reload_main_window(app: &AppHandle) {
    show_main_window(app);
    if let Some(window) = app.get_webview_window("main") {
        match HOME_URL.parse::<tauri::Url>() {
            Ok(url) => {
                if let Err(error) = window.navigate(url) {
                    eprintln!("[deepseek-desktop] no se pudo recargar DeepSeek: {error}");
                }
            }
            Err(error) => eprintln!("[deepseek-desktop] URL de inicio invalida: {error}"),
        }
    }
}

fn show_about(app: &AppHandle) {
    let state = app.state::<AppState>();
    let s = state.lang.strings();
    let version = app.package_info().version.to_string();
    let detail = s.about_detail.replace("{version}", &version);
    let message = format!("{}\n\n{}", s.app_name, detail);
    app.dialog()
        .message(message)
        .title(s.about_title)
        .kind(MessageDialogKind::Info)
        .show(|_| {});
}

fn quit_app(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.quitting.store(true, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window("main") {
        window_state::save_now(app, &window);
    }
    app.exit(0);
}

fn handle_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    match event.id().as_ref() {
        "tray-show" => show_main_window(app),
        "tray-hide" => hide_main_window(app),
        "tray-reload" => reload_main_window(app),
        "tray-about" => show_about(app),
        "tray-quit" => quit_app(app),
        "context-open-link" => {
            let state = app.state::<AppState>();
            let url = state
                .pending_link
                .lock()
                .ok()
                .and_then(|mut guard| guard.take());
            if let Some(raw) = url {
                if let Ok(parsed) = tauri::Url::parse(&raw) {
                    eprintln!(
                        "[deepseek-desktop] enlace del menu contextual abierto en el navegador: {parsed}"
                    );
                    open_external(app, &parsed);
                }
            }
        }
        _ => {}
    }
}

fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let s = state.lang.strings();

    let show = MenuItemBuilder::with_id("tray-show", s.show).build(app)?;
    let hide = MenuItemBuilder::with_id("tray-hide", s.hide).build(app)?;
    let reload = MenuItemBuilder::with_id("tray-reload", s.reload).build(app)?;
    let about = MenuItemBuilder::with_id("tray-about", s.about).build(app)?;
    let quit = MenuItemBuilder::with_id("tray-quit", s.quit).build(app)?;
    let menu = MenuBuilder::new(app)
        .item(&show)
        .item(&hide)
        .item(&reload)
        .separator()
        .item(&about)
        .separator()
        .item(&quit)
        .build()?;

    let icon = app
        .default_window_icon()
        .cloned()
        .or_else(|| tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png")).ok());

    let app_for_tray = app.clone();
    let mut builder = TrayIconBuilder::with_id("main-tray")
        .tooltip(s.app_name)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(move |_tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(&app_for_tray);
            }
        });

    if let Some(icon) = icon {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

fn permission_response(
    webview: &tauri::Webview,
    kind: tauri::webview::PermissionKind,
) -> tauri::webview::PermissionResponse {
    use tauri::webview::{PermissionKind, PermissionResponse};

    let url = webview.url().ok();
    let on_deepseek = url.as_ref().is_some_and(is_deepseek_url);
    let on_allowed = on_deepseek || url.as_ref().is_some_and(is_auth_url);

    let allowed = match kind {
        PermissionKind::Notifications | PermissionKind::Autoplay => on_allowed,
        PermissionKind::Camera | PermissionKind::Microphone => on_deepseek,
        _ => false,
    };

    if allowed {
        PermissionResponse::Allow
    } else {
        eprintln!(
            "[deepseek-desktop] permiso denegado: {kind} ({})",
            url.as_ref().map(|u| u.as_str()).unwrap_or("url desconocida")
        );
        PermissionResponse::Deny
    }
}

#[cfg(windows)]
fn set_app_user_model_id() {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "shell32")]
    extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }

    let app_id: Vec<u16> = std::ffi::OsStr::new(APP_USER_MODEL_ID)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
    }
}

#[cfg(not(windows))]
fn set_app_user_model_id() {}

// wry destroys only the WebView child when a popup calls window.close(), leaving
// the native Tauri window behind. On Windows, watch for that child disappearing
// and close the whole popup window, then return focus to the main window.
#[cfg(windows)]
fn watch_popup_close(app: AppHandle, label: String, top_hwnd: isize) {
    use std::time::Duration;

    #[link(name = "user32")]
    extern "system" {
        fn IsWindow(hwnd: isize) -> i32;
        fn FindWindowExW(
            parent: isize,
            child_after: isize,
            class_name: *const u16,
            window_name: *const u16,
        ) -> isize;
    }

    std::thread::spawn(move || {
        let class_name: Vec<u16> = "WRY_WEBVIEW\0".encode_utf16().collect();

        loop {
            std::thread::sleep(Duration::from_millis(150));

            if unsafe { IsWindow(top_hwnd) } == 0 {
                return;
            }

            let has_webview = unsafe {
                FindWindowExW(top_hwnd, 0, class_name.as_ptr(), std::ptr::null())
            } != 0;

            if has_webview {
                continue;
            }

            let app_for_close = app.clone();
            let label_for_close = label.clone();
            let _ = app.run_on_main_thread(move || {
                if let Some(window) = app_for_close.get_webview_window(&label_for_close) {
                    let _ = window.close();
                }
                if let Some(main) = app_for_close.get_webview_window("main") {
                    let _ = main.set_focus();
                }
            });
            return;
        }
    });
}

fn main() {
    set_app_user_model_id();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .on_permission_request(|webview, kind| permission_response(&webview, kind))
        .on_menu_event(handle_menu_event)
        .invoke_handler(tauri::generate_handler![show_context_menu])
        .setup(|app| {
            let app_handle = app.handle().clone();
            let lang = i18n::Lang::detect();
            app.manage(AppState {
                lang,
                quitting: AtomicBool::new(false),
                tray_available: AtomicBool::new(false),
                showing_error_page: AtomicBool::new(false),
                normal_bounds: Mutex::new(None),
                pending_link: Mutex::new(None),
            });

            let initial_state = window_state::load(&app_handle);
            let start_url: tauri::Url = HOME_URL.parse()?;
            let app_for_main_navigation = app_handle.clone();
            let app_for_page_load = app_handle.clone();
            let app_for_new_window = app_handle.clone();

            let main_window =
                tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(start_url))
                    .title(APP_NAME)
                    .inner_size(initial_state.width as f64, initial_state.height as f64)
                    .visible(false)
                    .disable_drag_drop_handler()
                    .initialization_script(EXTERNAL_LINKS_SCRIPT)
                    .initialization_script(CONTEXT_MENU_SCRIPT)
                    .devtools(cfg!(debug_assertions))
                    .on_document_title_changed(|window, title| {
                        let title = title.trim();
                        if !title.is_empty() {
                            if let Err(error) = window.set_title(title) {
                                eprintln!(
                                    "[deepseek-desktop] no se pudo actualizar el titulo de la ventana: {error}"
                                );
                            }
                        }
                    })
                    .on_navigation(move |url| {
                        allow_navigation_or_open_external(&app_for_main_navigation, url)
                    })
                    .on_page_load(move |webview, payload| match payload.event() {
                        tauri::webview::PageLoadEvent::Started => {
                            if is_deepseek_url(payload.url()) {
                                app_for_page_load
                                    .state::<AppState>()
                                    .showing_error_page
                                    .store(false, Ordering::SeqCst);
                            }
                        }
                        tauri::webview::PageLoadEvent::Finished => {
                            let _ = webview.eval(LOAD_ERROR_CHECK_SCRIPT);
                        }
                    })
                    .on_download(|_webview, event| {
                        match event {
                            tauri::webview::DownloadEvent::Requested { url, destination } => {
                                eprintln!(
                                    "[deepseek-desktop] descarga solicitada: {url} -> {}",
                                    destination.display()
                                );
                            }
                            tauri::webview::DownloadEvent::Finished { url, path, success } => {
                                eprintln!(
                                    "[deepseek-desktop] descarga finalizada: {url} exito={success} ruta={path:?}"
                                );
                            }
                            _ => {}
                        }
                        true
                    })
                    .on_new_window(move |url, features| {
                        if !is_auth_url(&url) {
                            if is_web_url(&url) {
                                eprintln!(
                                    "[deepseek-desktop] ventana emergente externa enviada al navegador: {url}"
                                );
                                open_external(&app_for_new_window, &url);
                            }
                            return tauri::webview::NewWindowResponse::Deny;
                        }

                        let label = format!(
                            "auth-{}",
                            AUTH_WINDOW_COUNTER.fetch_add(1, Ordering::Relaxed) + 1
                        );
                        eprintln!("[deepseek-desktop] abriendo ventana emergente de autenticacion: {url}");

                        let app_for_popup_navigation = app_for_new_window.clone();
                        let window = tauri::WebviewWindowBuilder::new(
                            &app_for_new_window,
                            &label,
                            tauri::WebviewUrl::External(
                                "about:blank".parse().expect("about:blank es una URL valida"),
                            ),
                        )
                        .title("Iniciar sesión - DeepSeek")
                        .inner_size(520.0, 720.0)
                        .min_inner_size(400.0, 500.0)
                        .window_features(features)
                        .disable_drag_drop_handler()
                        .initialization_script(EXTERNAL_LINKS_SCRIPT)
                        .initialization_script(CONTEXT_MENU_SCRIPT)
                        .devtools(cfg!(debug_assertions))
                        .on_navigation(move |url| {
                            if url.as_str() == "about:blank" {
                                return true;
                            }
                            allow_navigation_or_open_external(&app_for_popup_navigation, url)
                        })
                        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                        .on_document_title_changed(|window, title| {
                            if let Err(error) = window.set_title(&title) {
                                eprintln!(
                                    "[deepseek-desktop] no se pudo actualizar el titulo emergente: {error}"
                                );
                            }
                        })
                        .build();

                        match window {
                            Ok(window) => {
                                #[cfg(windows)]
                                match window.hwnd() {
                                    Ok(hwnd) => watch_popup_close(
                                        app_for_new_window.clone(),
                                        label.clone(),
                                        hwnd.0 as isize,
                                    ),
                                    Err(error) => eprintln!(
                                        "[deepseek-desktop] no se pudo obtener el HWND emergente: {error}"
                                    ),
                                }
                                let _ = window.set_focus();
                                tauri::webview::NewWindowResponse::Create { window }
                            }
                            Err(error) => {
                                eprintln!(
                                    "[deepseek-desktop] no se pudo crear la ventana emergente: {error}"
                                );
                                tauri::webview::NewWindowResponse::Deny
                            }
                        }
                    })
                    .build()?;

            if let Err(error) = window_state::apply_initial_bounds(&main_window, &initial_state) {
                eprintln!("[deepseek-desktop] no se pudo aplicar el estado de la ventana: {error}");
            }
            window_state::attach_main_window_handlers(&main_window, &app_handle);

            if initial_state.maximized {
                if let Err(error) = main_window.maximize() {
                    eprintln!("[deepseek-desktop] no se pudo maximizar la ventana: {error}");
                }
            }
            main_window.show()?;

            match create_tray(&app_handle) {
                Ok(()) => app
                    .state::<AppState>()
                    .tray_available
                    .store(true, Ordering::SeqCst),
                Err(error) => {
                    eprintln!("[deepseek-desktop] {}: {error}", lang.strings().tray_unavailable);
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al iniciar DeepSeek Desktop (Tauri)");
}
