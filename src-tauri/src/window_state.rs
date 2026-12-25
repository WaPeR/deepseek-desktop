use crate::AppState;
use serde::Serialize;
use std::sync::atomic::Ordering;
use std::{fs, path::PathBuf};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewWindow, WindowEvent};

pub const DEFAULT_WIDTH: u32 = 1280;
pub const DEFAULT_HEIGHT: u32 = 800;
pub const MIN_WIDTH: u32 = 800;
pub const MIN_HEIGHT: u32 = 600;

const WINDOW_STATE_FILE: &str = "window-state.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowState {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            maximized: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize)]
struct StoredWindowState {
    #[serde(skip_serializing_if = "Option::is_none")]
    x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    y: Option<i32>,
    width: u32,
    height: u32,
    maximized: bool,
}

fn state_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(WINDOW_STATE_FILE))
}

fn is_position_visible(app: &AppHandle, x: i32, y: i32, width: u32, height: u32) -> bool {
    let Ok(monitors) = app.available_monitors() else {
        return false;
    };

    monitors.iter().any(|monitor| {
        let scale = monitor.scale_factor();
        if !scale.is_finite() || scale <= 0.0 {
            return false;
        }

        let work_area = monitor.work_area();
        let monitor_x = work_area.position.x as f64 / scale;
        let monitor_y = work_area.position.y as f64 / scale;
        let monitor_width = work_area.size.width as f64 / scale;
        let monitor_height = work_area.size.height as f64 / scale;

        let visible_width = (x as f64 + width as f64).min(monitor_x + monitor_width)
            - (x as f64).max(monitor_x);
        let visible_height = (y as f64 + height as f64).min(monitor_y + monitor_height)
            - (y as f64).max(monitor_y);

        visible_width >= 100.0 && visible_height >= 50.0
    })
}

pub fn load(app: &AppHandle) -> WindowState {
    let Some(path) = state_path(app) else {
        return WindowState::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return WindowState::default();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return WindowState::default();
    };

    let Some(width) = value
        .get("width")
        .and_then(serde_json::Value::as_f64)
        .filter(|v| v.is_finite())
    else {
        return WindowState::default();
    };
    let Some(height) = value
        .get("height")
        .and_then(serde_json::Value::as_f64)
        .filter(|v| v.is_finite())
    else {
        return WindowState::default();
    };

    let width = width.round().clamp(MIN_WIDTH as f64, 100_000.0) as u32;
    let height = height.round().clamp(MIN_HEIGHT as f64, 100_000.0) as u32;
    let maximized = value
        .get("maximized")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);

    let x = value
        .get("x")
        .and_then(serde_json::Value::as_f64)
        .filter(|v| v.is_finite())
        .map(|v| v.round().clamp(-1_000_000.0, 1_000_000.0) as i32);
    let y = value
        .get("y")
        .and_then(serde_json::Value::as_f64)
        .filter(|v| v.is_finite())
        .map(|v| v.round().clamp(-1_000_000.0, 1_000_000.0) as i32);

    let (x, y) = match (x, y) {
        (Some(x), Some(y)) if is_position_visible(app, x, y, width, height) => (Some(x), Some(y)),
        _ => (None, None),
    };

    WindowState {
        x,
        y,
        width,
        height,
        maximized,
    }
}

pub fn save(app: &AppHandle, state: &WindowState) -> Result<(), String> {
    let Some(path) = state_path(app) else {
        return Err("no se pudo resolver la carpeta de datos de la aplicacion".into());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    let payload = StoredWindowState {
        x: state.x,
        y: state.y,
        width: state.width.max(MIN_WIDTH),
        height: state.height.max(MIN_HEIGHT),
        maximized: state.maximized,
    };
    let json = serde_json::to_string(&payload).map_err(|error| error.to_string())?;
    fs::write(path, json).map_err(|error| error.to_string())
}

pub fn outer_bounds(window: &WebviewWindow) -> Option<Bounds> {
    let scale = window.scale_factor().ok()?;
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    if size.width == 0 || size.height == 0 {
        return None;
    }

    Some(Bounds {
        x: (position.x as f64 / scale).round() as i32,
        y: (position.y as f64 / scale).round() as i32,
        width: (size.width as f64 / scale).round().max(1.0) as u32,
        height: (size.height as f64 / scale).round().max(1.0) as u32,
    })
}

// Electron guarda el tamano exterior de la ventana. Tauri solo permite fijar el
// tamano interior, asi que medimos el marco real de la ventana y compensamos.
pub fn apply_initial_bounds(window: &WebviewWindow, state: &WindowState) -> Result<(), String> {
    let scale = window.scale_factor().map_err(|error| error.to_string())?;
    if !scale.is_finite() || scale <= 0.0 {
        return Err("factor de escala de ventana invalido".into());
    }

    let inner = window.inner_size().map_err(|error| error.to_string())?;
    let outer = window.outer_size().map_err(|error| error.to_string())?;
    let frame_width = outer.width.saturating_sub(inner.width);
    let frame_height = outer.height.saturating_sub(inner.height);

    let inner_logical_for_outer = |outer_logical: u32| -> f64 {
        let outer_physical = (outer_logical as f64 * scale).round().max(1.0) as u32;
        let inner_physical = outer_physical.saturating_sub(frame_width).max(1);
        inner_physical as f64 / scale
    };
    let inner_logical_for_outer_height = |outer_logical: u32| -> f64 {
        let outer_physical = (outer_logical as f64 * scale).round().max(1.0) as u32;
        let inner_physical = outer_physical.saturating_sub(frame_height).max(1);
        inner_physical as f64 / scale
    };

    window
        .set_min_size(Some(LogicalSize::new(
            inner_logical_for_outer(MIN_WIDTH),
            inner_logical_for_outer_height(MIN_HEIGHT),
        )))
        .map_err(|error| error.to_string())?;
    window
        .set_size(LogicalSize::new(
            inner_logical_for_outer(state.width),
            inner_logical_for_outer_height(state.height),
        ))
        .map_err(|error| error.to_string())?;

    if let (Some(x), Some(y)) = (state.x, state.y) {
        window
            .set_position(LogicalPosition::new(x as f64, y as f64))
            .map_err(|error| error.to_string())?;
    }

    Ok(())
}

#[cfg(windows)]
fn is_window_maximized(window: &WebviewWindow) -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn IsZoomed(hwnd: isize) -> i32;
    }

    // tao actualiza su bandera MAXIMIZED despues de emitir parte de los eventos
    // de tamano; consultamos el estado nativo para no guardar el tamano
    // maximizado como si fuera el tamano normal.
    match window.hwnd() {
        Ok(hwnd) if unsafe { IsZoomed(hwnd.0 as isize) } != 0 => true,
        _ => window.is_maximized().unwrap_or(false),
    }
}

#[cfg(not(windows))]
fn is_window_maximized(window: &WebviewWindow) -> bool {
    window.is_maximized().unwrap_or(false)
}

fn capture_normal_bounds(window: &WebviewWindow, app: &AppHandle) {
    let is_special = is_window_maximized(window)
        || window.is_minimized().unwrap_or(false)
        || window.is_fullscreen().unwrap_or(false);
    if is_special {
        return;
    }

    if let Some(bounds) = outer_bounds(window) {
        if let Ok(mut guard) = app.state::<AppState>().normal_bounds.lock() {
            *guard = Some(bounds);
        }
    }
}

fn save_current_state(app: &AppHandle, window: &WebviewWindow) {
    let maximized = is_window_maximized(window);
    let is_minimized = window.is_minimized().unwrap_or(false);
    let is_fullscreen = window.is_fullscreen().unwrap_or(false);

    if !maximized && !is_minimized && !is_fullscreen {
        capture_normal_bounds(window, app);
    }

    let bounds = app
        .state::<AppState>()
        .normal_bounds
        .lock()
        .ok()
        .and_then(|guard| *guard);
    let Some(bounds) = bounds else {
        return;
    };

    let state = WindowState {
        x: Some(bounds.x),
        y: Some(bounds.y),
        width: bounds.width,
        height: bounds.height,
        maximized,
    };

    if let Err(error) = save(app, &state) {
        eprintln!("[deepseek-desktop] no se pudo guardar el estado de la ventana: {error}");
    }
}

pub fn save_now(app: &AppHandle, window: &WebviewWindow) {
    save_current_state(app, window);
}

pub fn attach_main_window_handlers(window: &WebviewWindow, app: &AppHandle) {
    if let Some(bounds) = outer_bounds(window) {
        if let Ok(mut guard) = app.state::<AppState>().normal_bounds.lock() {
            *guard = Some(bounds);
        }
    }

    let window_for_events = window.clone();
    let app_for_events = app.clone();

    window.on_window_event(move |event| match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            capture_normal_bounds(&window_for_events, &app_for_events);
        }
        WindowEvent::CloseRequested { api, .. } => {
            save_current_state(&app_for_events, &window_for_events);
            let state = app_for_events.state::<AppState>();
            if !state.quitting.load(Ordering::SeqCst)
                && state.tray_available.load(Ordering::SeqCst)
            {
                api.prevent_close();
                let _ = window_for_events.hide();
            }
        }
        _ => {}
    });
}
