const {
  app,
  BrowserWindow,
  Menu,
  Tray,
  dialog,
  nativeImage,
  screen,
  session,
  shell,
} = require('electron');
const fs = require('fs');
const path = require('path');

const APP_ID = 'com.doxdk.deepseek';
const APP_NAME = 'DeepSeek Desktop';
const HOME_URL = 'https://chat.deepseek.com/';
const ICON_PATH = path.join(__dirname, 'deepseek-logo.png');

const DEFAULT_WIDTH = 1280;
const DEFAULT_HEIGHT = 800;
const MIN_WIDTH = 800;
const MIN_HEIGHT = 600;
const WINDOW_STATE_FILE = 'window-state.json';

const AUTH_HOSTS = [
  'accounts.google.com',
  'appleid.apple.com',
  'login.live.com',
  'login.microsoftonline.com',
  'github.com',
];

const ALLOWED_PERMISSIONS = new Set([
  'notifications',
  'clipboard-sanitized-write',
  'fullscreen',
  'media',
]);

// ---------------------------------------------------------------------------
// Idioma
// ---------------------------------------------------------------------------

function getSystemLocale() {
  const envLocale = (
    process.env.LC_ALL ||
    process.env.LC_MESSAGES ||
    process.env.LANG ||
    ''
  ).trim();
  // En Linux, LANG puede ser "es_ES.UTF-8" o "C". Normalizamos el primero y
  // descartamos los valores genéricos para dejar que Intl resuelva el idioma.
  const usableEnvLocale = /^(C|POSIX)$/i.test(envLocale) ? '' : envLocale;
  const intlLocale = Intl.DateTimeFormat().resolvedOptions().locale;
  return (usableEnvLocale || intlLocale || 'en-US')
    .split(/[.@]/)[0]
    .replace(/_/g, '-');
}

const systemLocale = getSystemLocale();
// La interfaz local está disponible en castellano e inglés. Si el sistema usa
// otro idioma, la web seguirá abriéndose en ese idioma y la interfaz local en inglés.
const uiLang = systemLocale.toLowerCase().startsWith('es') ? 'es' : 'en';
const acceptLanguages = Array.from(
  new Set([systemLocale, systemLocale.split('-')[0], 'en'])
)
  .filter(Boolean)
  .join(',');

app.commandLine.appendSwitch('lang', systemLocale);
app.commandLine.appendSwitch('accept-lang', acceptLanguages);

const STRINGS = {
  es: {
    appName: APP_NAME,
    show: 'Mostrar DeepSeek',
    hide: 'Ocultar DeepSeek',
    reload: 'Recargar DeepSeek',
    about: 'Acerca de DeepSeek Desktop',
    quit: 'Salir de DeepSeek',
    edit: 'Edición',
    view: 'Ver',
    window: 'Ventana',
    help: 'Ayuda',
    undo: 'Deshacer',
    redo: 'Rehacer',
    cut: 'Cortar',
    copy: 'Copiar',
    paste: 'Pegar',
    selectAll: 'Seleccionar todo',
    reloadPage: 'Recargar',
    forceReload: 'Forzar recarga',
    toggleDevTools: 'Herramientas de desarrollo',
    resetZoom: 'Tamaño original',
    zoomIn: 'Ampliar',
    zoomOut: 'Reducir',
    fullscreen: 'Pantalla completa',
    minimize: 'Minimizar',
    close: 'Cerrar',
    openLink: 'Abrir enlace en el navegador',
    hideOthers: 'Ocultar las demás',
    showAll: 'Mostrar todo',
    aboutTitle: 'Acerca de',
    aboutDetail:
      'Aplicación de escritorio no oficial para DeepSeek.\n\n' +
      'Basada en el proyecto de doxdk (licencia MIT).\n' +
      'Versión %s',
    trayUnavailable:
      'La bandeja del sistema no está disponible en este entorno.',
  },
  en: {
    appName: APP_NAME,
    show: 'Show DeepSeek',
    hide: 'Hide DeepSeek',
    reload: 'Reload DeepSeek',
    about: 'About DeepSeek Desktop',
    quit: 'Quit DeepSeek',
    edit: 'Edit',
    view: 'View',
    window: 'Window',
    help: 'Help',
    undo: 'Undo',
    redo: 'Redo',
    cut: 'Cut',
    copy: 'Copy',
    paste: 'Paste',
    selectAll: 'Select All',
    reloadPage: 'Reload',
    forceReload: 'Force Reload',
    toggleDevTools: 'Developer Tools',
    resetZoom: 'Actual Size',
    zoomIn: 'Zoom In',
    zoomOut: 'Zoom Out',
    fullscreen: 'Toggle Full Screen',
    minimize: 'Minimize',
    close: 'Close',
    openLink: 'Open link in browser',
    hideOthers: 'Hide Others',
    showAll: 'Show All',
    aboutTitle: 'About',
    aboutDetail:
      'Unofficial desktop application for DeepSeek.\n\n' +
      'Based on the project by doxdk (MIT license).\n' +
      'Version %s',
    trayUnavailable: 'The system tray is not available in this environment.',
  },
};

const t = STRINGS[uiLang];

function format(template, ...args) {
  let index = 0;
  return template.replace(/%s/g, () => String(args[index++] ?? ''));
}

// ---------------------------------------------------------------------------
// Utilidades de URL
// ---------------------------------------------------------------------------

function parseWebUrl(raw) {
  try {
    const url = new URL(raw);
    return url.protocol === 'http:' || url.protocol === 'https:' ? url : null;
  } catch {
    return null;
  }
}

function parseHttpsUrl(raw) {
  const url = parseWebUrl(raw);
  return url && url.protocol === 'https:' ? url : null;
}

function isDeepSeekUrl(raw) {
  const url = parseHttpsUrl(raw);
  if (!url) return false;
  return (
    url.hostname === 'deepseek.com' ||
    url.hostname.endsWith('.deepseek.com')
  );
}

function isAuthUrl(raw) {
  const url = parseHttpsUrl(raw);
  if (!url) return false;
  return AUTH_HOSTS.some(
    (host) => url.hostname === host || url.hostname.endsWith(`.${host}`)
  );
}

function isAllowedUrl(raw) {
  return isDeepSeekUrl(raw) || isAuthUrl(raw);
}

function openExternalSafe(raw) {
  const url = parseWebUrl(raw);
  if (url) {
    shell.openExternal(url.toString()).catch(() => {});
  }
}

// ---------------------------------------------------------------------------
// Ventana principal
// ---------------------------------------------------------------------------

let mainWindow = null;
let tray = null;
let isQuitting = false;
let showingErrorPage = false;

function showWindow() {
  if (!mainWindow || mainWindow.isDestroyed()) {
    createMainWindow();
    return;
  }
  if (mainWindow.isMinimized()) mainWindow.restore();
  mainWindow.show();
  mainWindow.focus();
}

function toggleWindow() {
  if (!mainWindow || mainWindow.isDestroyed()) {
    createMainWindow();
    return;
  }
  if (mainWindow.isVisible()) {
    mainWindow.hide();
  } else {
    showWindow();
  }
}

function quitApp() {
  isQuitting = true;
  app.quit();
}

function showAboutDialog() {
  const options = {
    type: 'info',
    title: t.aboutTitle,
    message: APP_NAME,
    detail: format(t.aboutDetail, app.getVersion()),
    buttons: ['OK'],
    noLink: true,
  };
  if (mainWindow && !mainWindow.isDestroyed()) {
    dialog.showMessageBox(mainWindow, options).catch(() => {});
  } else {
    dialog.showMessageBox(options).catch(() => {});
  }
}

function showErrorPage(errorCode, errorDescription) {
  if (!mainWindow || mainWindow.isDestroyed()) return;
  showingErrorPage = true;
  mainWindow
    .loadFile(path.join(__dirname, 'index.html'), {
      query: {
        lang: uiLang,
        code: String(errorCode ?? ''),
        description: String(errorDescription ?? ''),
      },
    })
    .then(() => {
      if (mainWindow && !mainWindow.isDestroyed()) mainWindow.show();
    })
    .catch(() => {});
}

function handleWindowOpen({ url }) {
  if (isAllowedUrl(url)) {
    return {
      action: 'allow',
      overrideBrowserWindowOptions: {
        width: 540,
        height: 720,
        parent: mainWindow || undefined,
        modal: false,
        autoHideMenuBar: true,
        backgroundColor: '#0b0d14',
        icon: ICON_PATH,
        webPreferences: {
          nodeIntegration: false,
          contextIsolation: true,
          sandbox: true,
          webSecurity: true,
          devTools: !app.isPackaged,
        },
      },
    };
  }

  openExternalSafe(url);
  return { action: 'deny' };
}

function handleWillNavigate(event, url) {
  if (!url || url.startsWith('about:')) {
    event.preventDefault();
    return;
  }
  if (isAllowedUrl(url)) return;
  event.preventDefault();
  openExternalSafe(url);
}

function handleDidFailLoad(
  event,
  errorCode,
  errorDescription,
  validatedURL,
  isMainFrame
) {
  if (!isMainFrame || errorCode === -3 || showingErrorPage) return;
  if (validatedURL && validatedURL.startsWith('file://')) return;
  showErrorPage(errorCode, errorDescription);
}

function getWindowStatePath() {
  return path.join(app.getPath('userData'), WINDOW_STATE_FILE);
}

function loadWindowState() {
  try {
    const raw = fs.readFileSync(getWindowStatePath(), 'utf8');
    const state = JSON.parse(raw);
    const width = Number(state.width);
    const height = Number(state.height);
    if (!Number.isFinite(width) || !Number.isFinite(height)) return null;

    const bounds = {
      width: Math.max(MIN_WIDTH, Math.round(width)),
      height: Math.max(MIN_HEIGHT, Math.round(height)),
      maximized: state.maximized === true,
    };

    const x = Number(state.x);
    const y = Number(state.y);
    if (!Number.isFinite(x) || !Number.isFinite(y)) return bounds;

    // Solo se restaura la posición si la ventana sigue siendo visible en
    // algún monitor; si se desconectó una pantalla, se usa la posición
    // predeterminada para no abrirla fuera de la vista.
    const isVisible = screen.getAllDisplays().some(({ workArea }) => {
      const visibleWidth =
        Math.min(x + bounds.width, workArea.x + workArea.width) -
        Math.max(x, workArea.x);
      const visibleHeight =
        Math.min(y + bounds.height, workArea.y + workArea.height) -
        Math.max(y, workArea.y);
      return visibleWidth >= 100 && visibleHeight >= 50;
    });

    if (isVisible) {
      bounds.x = Math.round(x);
      bounds.y = Math.round(y);
    }
    return bounds;
  } catch {
    return null;
  }
}

function saveWindowState(window) {
  if (!window || window.isDestroyed()) return;
  try {
    const bounds = window.getNormalBounds();
    const state = {
      x: bounds.x,
      y: bounds.y,
      width: bounds.width,
      height: bounds.height,
      maximized: window.isMaximized(),
    };
    const file = getWindowStatePath();
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, JSON.stringify(state), 'utf8');
  } catch (error) {
    console.warn('No se pudo guardar el tamaño de la ventana.', error.message);
  }
}

function buildContextMenuTemplate(params) {
  const template = [];
  const hasSelection = params.selectionText.trim().length > 0;

  if (params.isEditable) {
    template.push(
      { role: 'undo', label: t.undo, enabled: params.editFlags.canUndo },
      { role: 'redo', label: t.redo, enabled: params.editFlags.canRedo },
      { type: 'separator' },
      { role: 'cut', label: t.cut, enabled: params.editFlags.canCut },
      { role: 'copy', label: t.copy, enabled: params.editFlags.canCopy },
      { role: 'paste', label: t.paste, enabled: params.editFlags.canPaste },
      {
        role: 'selectAll',
        label: t.selectAll,
        enabled: params.editFlags.canSelectAll,
      }
    );
  } else if (hasSelection) {
    template.push(
      { role: 'copy', label: t.copy },
      { type: 'separator' },
      { role: 'selectAll', label: t.selectAll }
    );
  }

  if (params.linkURL) {
    if (template.length) template.push({ type: 'separator' });
    template.push({
      label: t.openLink,
      click: () => openExternalSafe(params.linkURL),
    });
  }

  return template;
}

function attachContextMenu(contents) {
  contents.on('context-menu', (event, params) => {
    const template = buildContextMenuTemplate(params);
    if (!template.length) return;
    const window = BrowserWindow.fromWebContents(contents);
    Menu.buildFromTemplate(template).popup({
      window: window || undefined,
    });
  });
}

function createMainWindow() {
  const windowState = loadWindowState();
  const windowOptions = {
    width: windowState ? windowState.width : DEFAULT_WIDTH,
    height: windowState ? windowState.height : DEFAULT_HEIGHT,
    minWidth: MIN_WIDTH,
    minHeight: MIN_HEIGHT,
    title: APP_NAME,
    icon: ICON_PATH,
    backgroundColor: '#0b0d14',
    show: false,
    autoHideMenuBar: true,
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
      webSecurity: true,
      allowRunningInsecureContent: false,
      devTools: !app.isPackaged,
      spellcheck: true,
    },
  };

  if (windowState && windowState.x !== undefined) {
    windowOptions.x = windowState.x;
    windowOptions.y = windowState.y;
  }

  mainWindow = new BrowserWindow(windowOptions);

  mainWindow.once('ready-to-show', () => {
    if (!mainWindow || mainWindow.isDestroyed()) return;
    if (windowState && windowState.maximized) mainWindow.maximize();
    mainWindow.show();
  });

  mainWindow.webContents.setWindowOpenHandler(handleWindowOpen);
  mainWindow.webContents.on('will-navigate', handleWillNavigate);
  mainWindow.webContents.on('will-attach-webview', (event) =>
    event.preventDefault()
  );
  mainWindow.webContents.on('did-fail-load', handleDidFailLoad);
  mainWindow.webContents.on(
    'did-start-navigation',
    (event, url, isInPlace, isMainFrame) => {
      if (isMainFrame && isAllowedUrl(url)) showingErrorPage = false;
    }
  );

  mainWindow.on('close', (event) => {
    saveWindowState(mainWindow);
    // Sin bandeja no habría forma de recuperar la ventana: en ese caso se cierra.
    if (!isQuitting && tray) {
      event.preventDefault();
      mainWindow.hide();
    }
  });

  mainWindow.on('closed', () => {
    mainWindow = null;
  });

  mainWindow.loadURL(HOME_URL).catch(() => {});
  createTray();
}

// ---------------------------------------------------------------------------
// Bandeja del sistema
// ---------------------------------------------------------------------------

function createTray() {
  if (tray) return;
  try {
    const icon = nativeImage.createFromPath(ICON_PATH);
    const trayIcon = icon.isEmpty()
      ? ICON_PATH
      : icon.resize({ width: 16, height: 16 });

    tray = new Tray(trayIcon);
    tray.setToolTip(APP_NAME);
    tray.on('click', toggleWindow);
    updateTrayMenu();
  } catch (error) {
    tray = null;
    console.warn(t.trayUnavailable, error.message);
  }
}

function updateTrayMenu() {
  if (!tray) return;
  const menu = Menu.buildFromTemplate([
    { label: t.show, click: showWindow },
    { label: t.hide, click: () => mainWindow && mainWindow.hide() },
    { label: t.reload, click: () => {
      showWindow();
      if (mainWindow) mainWindow.loadURL(HOME_URL).catch(() => {});
    } },
    { type: 'separator' },
    { label: t.about, click: showAboutDialog },
    { type: 'separator' },
    { label: t.quit, click: quitApp },
  ]);
  tray.setContextMenu(menu);
}

// ---------------------------------------------------------------------------
// Menú de la aplicación
// ---------------------------------------------------------------------------

function buildApplicationMenu() {
  const isMac = process.platform === 'darwin';
  const template = [];

  if (isMac) {
    template.push({
      label: app.name,
      submenu: [
        { label: t.about, click: showAboutDialog },
        { type: 'separator' },
        { role: 'hide', label: t.hide },
        { role: 'hideOthers', label: t.hideOthers },
        { role: 'unhide', label: t.showAll },
        { type: 'separator' },
        { role: 'quit', label: t.quit },
      ],
    });
  }

  template.push({
    label: t.edit,
    submenu: [
      { role: 'undo', label: t.undo },
      { role: 'redo', label: t.redo },
      { type: 'separator' },
      { role: 'cut', label: t.cut },
      { role: 'copy', label: t.copy },
      { role: 'paste', label: t.paste },
      { role: 'selectAll', label: t.selectAll },
    ],
  });

  template.push({
    label: t.view,
    submenu: [
      { role: 'reload', label: t.reloadPage },
      { role: 'forceReload', label: t.forceReload },
      ...(app.isPackaged
        ? []
        : [{ role: 'toggleDevTools', label: t.toggleDevTools }]),
      { type: 'separator' },
      { role: 'resetZoom', label: t.resetZoom },
      { role: 'zoomIn', label: t.zoomIn },
      { role: 'zoomOut', label: t.zoomOut },
      { type: 'separator' },
      { role: 'togglefullscreen', label: t.fullscreen },
    ],
  });

  template.push({
    label: t.window,
    submenu: [
      { role: 'minimize', label: t.minimize },
      { role: 'close', label: t.close },
    ],
  });

  if (!isMac) {
    template.push({
      label: t.help,
      submenu: [{ label: t.about, click: showAboutDialog }],
    });
  }

  Menu.setApplicationMenu(Menu.buildFromTemplate(template));
}

// ---------------------------------------------------------------------------
// Sesión, permisos y ciclo de vida
// ---------------------------------------------------------------------------

function isAllowedPermission(permission, requestingUrl) {
  if (!ALLOWED_PERMISSIONS.has(permission)) return false;
  // El micrófono y la cámara solo se permiten en el dominio de DeepSeek.
  if (permission === 'media') return isDeepSeekUrl(requestingUrl);
  return isDeepSeekUrl(requestingUrl) || isAuthUrl(requestingUrl);
}

function configureSession() {
  const defaultSession = session.defaultSession;

  defaultSession.setPermissionRequestHandler(
    (webContents, permission, callback, details) => {
      const requestingUrl = details.requestingUrl || webContents.getURL();
      callback(isAllowedPermission(permission, requestingUrl));
    }
  );

  defaultSession.setPermissionCheckHandler(
    (webContents, permission, requestingOrigin) =>
      isAllowedPermission(permission, requestingOrigin)
  );

  defaultSession.webRequest.onBeforeSendHeaders((details, callback) => {
    details.requestHeaders['Accept-Language'] = acceptLanguages;
    callback({ requestHeaders: details.requestHeaders });
  });
}

app.setAppUserModelId(APP_ID);

const gotTheLock = app.requestSingleInstanceLock();

if (!gotTheLock) {
  app.quit();
} else {
  app.on('second-instance', showWindow);

  app.whenReady().then(() => {
    app.setAboutPanelOptions({
      applicationName: APP_NAME,
      applicationVersion: app.getVersion(),
      copyright: 'Copyright © 2025 doxdk',
    });
    configureSession();
    buildApplicationMenu();
    createMainWindow();
  });

  app.on('web-contents-created', (event, contents) => {
    contents.on('will-attach-webview', (event) => event.preventDefault());
    attachContextMenu(contents);
  });

  app.on('window-all-closed', () => {
    if (process.platform !== 'darwin' && !tray) app.quit();
  });

  app.on('activate', () => {
    if (mainWindow) {
      showWindow();
    } else {
      createMainWindow();
    }
  });

  app.on('before-quit', () => {
    isQuitting = true;
  });
}
