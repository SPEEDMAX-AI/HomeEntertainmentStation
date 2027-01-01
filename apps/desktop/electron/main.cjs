const { app, BrowserWindow, Menu, powerSaveBlocker, screen, ipcMain, globalShortcut } = require('electron');
const path = require('node:path');
const fs = require('node:fs');
const net = require('node:net');
const { spawn, spawnSync } = require('node:child_process');
const { pathToFileURL } = require('node:url');
const { registerIptvIpc } = require('./iptv.cjs');

// Minimal Win32 window control so the game underneath cannot keep receiving the
// controller while the TV shell owns the screen (XInput is shared, not exclusive).
let win32 = null;
try {
  const koffi = require('koffi');
  const user32 = koffi.load('user32.dll');
  const kernel32 = koffi.load('kernel32.dll');
  win32 = {
    getForeground: user32.func('void* __stdcall GetForegroundWindow()'),
    isWindow: user32.func('bool __stdcall IsWindow(void* hWnd)'),
    isVisible: user32.func('bool __stdcall IsWindowVisible(void* hWnd)'),
    isMinimized: user32.func('bool __stdcall IsIconic(void* hWnd)'),
    showAsync: user32.func('bool __stdcall ShowWindowAsync(void* hWnd, int nCmdShow)'),
    setForeground: user32.func('bool __stdcall SetForegroundWindow(void* hWnd)'),
    bringToTop: user32.func('bool __stdcall BringWindowToTop(void* hWnd)'),
    windowThread: user32.func('uint32_t __stdcall GetWindowThreadProcessId(void* hWnd, void* lpdwProcessId)'),
    attachInput: user32.func('bool __stdcall AttachThreadInput(uint32_t idAttach, uint32_t idAttachTo, bool fAttach)'),
    keybdEvent: user32.func('void __stdcall keybd_event(uint8_t vk, uint8_t scan, uint32_t flags, void* extra)'),
    windowText: user32.func('int __stdcall GetWindowTextW(void* hWnd, void* lpString, int nMaxCount)'),
    findWindow: user32.func('void* __stdcall FindWindowW(str16 className, str16 windowName)'),
    currentThread: kernel32.func('uint32_t __stdcall GetCurrentThreadId()'),
  };
} catch (error) {
  console.error('[win32] window helper unavailable:', error.message);
}

const adbForwardPath = process.env.ADB_PATH || path.join(process.env.LOCALAPPDATA || '', 'Android', 'Sdk', 'platform-tools', 'adb.exe');
const emulatorSerial = process.env.ANDROID_SERIAL || 'emulator-5554';
let forwardedPadPrevious = {};
let forwardedPadRepeatAt = 0;

function getWindowTitle(hwnd) {
  if (!win32 || !hwnd) return '';
  try {
    const buffer = Buffer.alloc(1024);
    win32.windowText(hwnd, buffer, 512);
    return buffer.toString('utf16le').split('\u0000')[0];
  } catch { return ''; }
}

function sendAdbKey(code) {
  try {
    const child = spawn(adbForwardPath, ['-s', emulatorSerial, 'shell', 'input', 'keyevent', String(code)], {
      windowsHide: true, stdio: 'ignore',
    });
    child.on('error', () => {});
    child.unref();
  } catch {}
}

// Android Emulator on Windows does not reliably translate XInput into Android TV
// D-pad events. When the emulator window is truly foreground, translate our bridge
// state into ADB key events so the controller always works inside Android TV.
function forwardControllerToEmulator(buttons) {
  if (!win32 || !buttons) return;
  try {
    const foreground = win32.getForeground();
    if (!foreground || isOwnWindow(foreground) || !/android emulator/i.test(getWindowTitle(foreground))) {
      forwardedPadPrevious = {};
      return;
    }
    const now = Date.now();
    const previous = forwardedPadPrevious;
    const directionKeys = [['up', 19], ['down', 20], ['left', 21], ['right', 22]];
    let anyDirection = false;
    for (const [name, code] of directionKeys) {
      if (!buttons[name]) continue;
      anyDirection = true;
      const justPressed = !previous[name];
      if (justPressed) {
        sendAdbKey(code);
        forwardedPadRepeatAt = now + 300;
      } else if (now >= forwardedPadRepeatAt) {
        sendAdbKey(code);
        forwardedPadRepeatAt = now + 130;
      }
    }
    if (!anyDirection) forwardedPadRepeatAt = 0;
    if (buttons.a && !previous.a) sendAdbKey(23); // KEYCODE_DPAD_CENTER
    if (buttons.b && !previous.b) sendAdbKey(4);  // KEYCODE_BACK
    if (buttons.view && !previous.view) sendAdbKey(3); // KEYCODE_HOME
    forwardedPadPrevious = { ...buttons };
  } catch {}
}

app.commandLine.appendSwitch('autoplay-policy', 'no-user-gesture-required');

const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  let mainWindow = null;
  let overlayWindow = null;
  let overlayTimer = null;
  let menuArmed = false;
  let menuDeadline = 0;
  let lastExternalWindow = null;
  let comboMenuEdgeAt = 0;
  let comboViewEdgeAt = 0;
  let comboArmed = true;
  let comboResetTimer = null;
  let bridgeProcess = null;
  let displayBlocker = null;
  let iptvHost = null;
  let backendPort = 4173;

  app.on('second-instance', () => {
    if (!mainWindow) return;
    if (mainWindow.isMinimized()) mainWindow.restore();
    mainWindow.show();
    mainWindow.focus();
  });

  function hideOverlay() {
    if (overlayTimer) { clearTimeout(overlayTimer); overlayTimer = null; }
    if (overlayWindow && !overlayWindow.isDestroyed()) overlayWindow.hide();
  }

  function showOverlay(mode, durationMs = 3200) {
    if (!overlayWindow || overlayWindow.isDestroyed()) return;
    if (overlayTimer) clearTimeout(overlayTimer);
    overlayWindow.webContents.executeJavaScript(`window.setOverlayMode && window.setOverlayMode(${JSON.stringify(mode)})`).catch(() => {});
    overlayWindow.setAlwaysOnTop(true, 'screen-saver');
    overlayWindow.showInactive();
    overlayWindow.moveTop();
    overlayTimer = setTimeout(() => {
      hideOverlay();
      menuArmed = false;
    }, durationMs);
  }

  function showTvWindow() {
    if (!mainWindow) return;
    hideOverlay();
    menuArmed = false;
    mainWindow.show();
    mainWindow.setAlwaysOnTop(true, 'screen-saver');
    mainWindow.moveTop();
    mainWindow.focus();
    if (win32) {
      try { forceForegroundWindow(nativeHwnd(mainWindow)); } catch {}
    }
    setTimeout(() => {
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.setAlwaysOnTop(false);
        if (win32) {
          try {
            const target = nativeHwnd(mainWindow);
            win32.bringToTop(target);
            win32.setForeground(target);
          } catch {}
        }
      }
    }, 180);
  }

  function toggleTvWindow() {
    if (!mainWindow) return;
    if (mainWindow.isVisible() && mainWindow.isFocused()) {
      // Hiding the TV shell reveals the last game / Android app underneath.
      mainWindow.hide();
      menuArmed = true;
      menuDeadline = Date.now() + 3200;
      showOverlay('hidden');
    } else {
      showTvWindow();
    }
  }

  function nativeHwnd(window) {
    if (!window || window.isDestroyed()) return null;
    const buffer = window.getNativeWindowHandle();
    return buffer.length >= 8 ? buffer.readBigUInt64LE(0) : BigInt(buffer.readUInt32LE(0));
  }

  function isOwnWindow(hwnd) {
    if (!hwnd) return false;
    return hwnd === nativeHwnd(mainWindow) || hwnd === nativeHwnd(overlayWindow);
  }

  function minimizeExternalWindow(hwnd) {
    if (!win32 || !hwnd) return false;
    try {
      if (!win32.isWindow(hwnd) || !win32.isVisible(hwnd) || win32.isMinimized(hwnd)) return true;
      return Boolean(win32.showAsync(hwnd, 6)); // SW_MINIMIZE
    } catch { return false; }
  }

  function forceForegroundWindow(hwnd) {
    if (!win32 || !hwnd) return;
    try {
      const foreground = win32.getForeground();
      const foregroundThread = foreground ? win32.windowThread(foreground, null) : 0;
      const current = win32.currentThread();
      if (foregroundThread) win32.attachInput(current, foregroundThread, true);
      // Alt tap unlocks the Windows foreground lock for both our TV shell and the
      // external game/emulator window we are restoring.
      win32.keybdEvent(0x12, 0, 0, null);
      win32.bringToTop(hwnd);
      win32.setForeground(hwnd);
      win32.keybdEvent(0x12, 0, 2, null);
      if (foregroundThread) win32.attachInput(current, foregroundThread, false);
    } catch {}
  }

  function restoreExternalWindow(hwnd) {
    if (!win32 || !hwnd) return;
    try {
      if (!win32.isWindow(hwnd)) { lastExternalWindow = null; return; }
      win32.showAsync(hwnd, 9); // SW_RESTORE
      forceForegroundWindow(hwnd);
    } catch {}
  }

  function tvIsForeground() {
    if (!mainWindow || !mainWindow.isVisible()) return false;
    if (win32) {
      try { return win32.getForeground() === nativeHwnd(mainWindow); } catch {}
    }
    return mainWindow.isFocused();
  }

  function findEmulatorWindow() {
    if (!win32) return null;
    try {
      const hwnd = win32.findWindow(null, 'Android Emulator - google_tv_1080p:5554');
      if (hwnd && win32.isWindow(hwnd)) return hwnd;
    } catch {}
    return null;
  }

  function handleAndroidLaunch() {
    if (!mainWindow) return;
    const emulator = findEmulatorWindow();
    if (!emulator) return;
    // Deep Link has been sent to Android TV: move the TV shell out of the way and
    // bring the GTV emulator window to the real foreground so the video is visible.
    lastExternalWindow = emulator;
    if (mainWindow.isVisible()) mainWindow.hide();
    restoreExternalWindow(emulator);
    showOverlay('hidden');
  }

  function handleMenuPress() {
    if (!mainWindow) return;
    const tvFocused = tvIsForeground();
    if (tvFocused) {
      // TV → game/app: hide the TV, restore the last external game/app window,
      // and show the reminder overlay without taking focus away from it.
      mainWindow.hide();
      restoreExternalWindow(lastExternalWindow);
      showOverlay('hidden');
      return;
    }

    if (win32) {
      try {
        // If the TV window is still visible underneath a game/app, remember and
        // minimize whatever external window currently owns the screen.
        if (mainWindow.isVisible()) {
          const foreground = win32.getForeground();
          if (foreground && !isOwnWindow(foreground) && win32.isWindow(foreground) && win32.isVisible(foreground)) {
            lastExternalWindow = foreground;
            win32.showAsync(foreground, 6); // SW_MINIMIZE
          }
        } else if (lastExternalWindow) {
          // TV was hidden and we restored the game/app: minimize it again so it
          // cannot receive XInput while the TV shell is active.
          win32.showAsync(lastExternalWindow, 6);
        }
      } catch {}
    }

    // Game/app currently owns the screen: one Start/Menu/Options press returns
    // immediately to the TV shell. No double-press timing window to miss.
    showTvWindow();
  }

  ipcMain.on('relay:toggle-window', toggleTvWindow);
  ipcMain.on('relay:focus-window', showTvWindow);
  ipcMain.on('relay:menu-press', handleMenuPress);
  ipcMain.handle('relay:is-fullscreen', () => Boolean(mainWindow?.isFullScreen()));
  ipcMain.on('relay:toggle-fullscreen', () => {
    if (!mainWindow) return;
    // This is a TV shell: the on-screen FULLSCREEN control always (re)enters native
    // fullscreen and never shrinks the window into a small desktop window.
    if (!mainWindow.isFullScreen()) mainWindow.setFullScreen(true);
    showTvWindow();
  });

  function portAvailable(port) {
    return new Promise((resolve) => {
      const tester = net.createServer();
      tester.once('error', () => resolve(false));
      tester.once('listening', () => tester.close(() => resolve(true)));
      tester.listen(port, '127.0.0.1');
    });
  }

  async function findFreePort(start) {
    for (let port = start; port < start + 50; port++) {
      if (await portAvailable(port)) return port;
    }
    throw new Error('No free local port found for TV backend.');
  }

  function seedCache() {
    const dataDir = path.join(app.getPath('userData'), 'data');
    const cacheDir = path.join(dataDir, '.cache');
    fs.mkdirSync(cacheDir, { recursive: true });
    const sourceDir = app.isPackaged
      ? path.join(process.resourcesPath, '.cache')
      : path.join(app.getAppPath(), '.cache');
    for (const filename of ['steam-library.json', 'steam-artwork.json']) {
      const destination = path.join(cacheDir, filename);
      const source = path.join(sourceDir, filename);
      if (!fs.existsSync(destination) && fs.existsSync(source)) {
        fs.copyFileSync(source, destination);
      }
    }
    process.env.RELAY_DATA_DIR = dataDir;
  }

  async function startBackend() {
    backendPort = await findFreePort(4173);
    process.env.PORT = String(backendPort);
    seedCache();
    // Ensure the Google TV emulator Launcher API is forwarded on localhost:8788.
    // The backend prefers 8788 (emulator) and falls back to 8787 (physical TV).
    try {
      const adbPath = process.env.ADB_PATH || path.join(process.env.LOCALAPPDATA || '', 'Android', 'Sdk', 'platform-tools', 'adb.exe');
      spawnSync(adbPath, ['-s', 'emulator-5554', 'forward', 'tcp:8788', 'tcp:8787'], { windowsHide: true, stdio: 'ignore', timeout: 3000 });
    } catch {}

    const serverUrl = pathToFileURL(path.join(app.getAppPath(), 'server.js')).href;
    const serverModule = await import(serverUrl);
    serverModule.setInputHook?.((event) => {
      if (event?.type === 'button-combo-hold' && mainWindow) {
        handleMenuPress();
      } else if (event?.type === 'input-state') {
        forwardControllerToEmulator(event.buttons);
      }
    });
    serverModule.setAndroidLaunchHook?.(handleAndroidLaunch);
    const base = `http://127.0.0.1:${backendPort}`;
    for (let attempt = 0; attempt < 40; attempt++) {
      try {
        const response = await fetch(`${base}/api/health`, { signal: AbortSignal.timeout(800) });
        if (response.ok) return base;
      } catch {}
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    throw new Error('TV backend did not become ready.');
  }

  function startGamepadBridge(baseUrl) {
    const script = app.isPackaged
      ? path.join(process.resourcesPath, 'scripts', 'xinput-bridge.ps1')
      : path.join(app.getAppPath(), 'scripts', 'xinput-bridge.ps1');
    if (!fs.existsSync(script)) return;
    bridgeProcess = spawn('powershell.exe', [
      '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass',
      '-WindowStyle', 'Hidden', '-File', script, '-Server', baseUrl,
    ], { windowsHide: true, stdio: 'ignore' });
    bridgeProcess.on('exit', () => { bridgeProcess = null; });
  }

  async function createOverlayWindow() {
    // screen.bounds is already in logical units (2560x1440 DIP on a 4K panel at 150%),
    // so place the overlay in those units and let Windows map it to physical pixels.
    const display = screen.getPrimaryDisplay();
    const logicalWidth = display.bounds.width;
    const logicalHeight = display.bounds.height;
    const width = 820;
    const height = 150;
    overlayWindow = new BrowserWindow({
      x: Math.round((logicalWidth - width) / 2),
      y: Math.round(logicalHeight - height - 58),
      width,
      height,
      frame: false,
      transparent: true,
      resizable: false,
      movable: false,
      minimizable: false,
      maximizable: false,
      fullscreenable: false,
      skipTaskbar: true,
      focusable: false,
      show: false,
      hasShadow: false,
      backgroundColor: '#00000000',
      webPreferences: {
        contextIsolation: true,
        nodeIntegration: false,
        sandbox: true,
        backgroundThrottling: false,
      },
    });
    overlayWindow.setIgnoreMouseEvents(true);
    overlayWindow.setAlwaysOnTop(true, 'screen-saver');
    overlayWindow.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true });
    await overlayWindow.loadFile(path.join(app.getAppPath(), 'electron', 'overlay.html'));
  }

  async function createWindow(baseUrl) {
    Menu.setApplicationMenu(null);
    // screen.bounds is logical DIP size: on a 3840x2160 panel at 150% it reports
    // 2560x1440 DIP. Creating the window at that logical size (and then entering
    // native fullscreen) fills the full 4K physical display without downscaling.
    const display = screen.getPrimaryDisplay();
    const windowWidth = display.bounds.width;
    const windowHeight = display.bounds.height;
    mainWindow = new BrowserWindow({
      x: display.bounds.x,
      y: display.bounds.y,
      width: windowWidth,
      height: windowHeight,
      useContentSize: true,
      fullscreen: false,
      frame: false,
      resizable: true,
      maximizable: true,
      fullscreenable: true,
      autoHideMenuBar: true,
      backgroundColor: '#000000',
      show: false,
      title: 'Relay TV',
      webPreferences: {
        preload: path.join(app.getAppPath(), 'electron', 'preload.cjs'),
        backgroundThrottling: false,
        contextIsolation: true,
        nodeIntegration: false,
        sandbox: true,
        spellcheck: false,
      },
    });

    mainWindow.once('ready-to-show', () => {
      mainWindow.setBounds({
        x: display.bounds.x,
        y: display.bounds.y,
        width: windowWidth,
        height: windowHeight,
      });
      mainWindow.show();
      // Enter real OS-level fullscreen instead of only looking borderless.
      mainWindow.setFullScreen(true);
      mainWindow.focus();
    });
    mainWindow.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
    const sendFullscreenState = () => {
      if (mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('relay:fullscreen-state', mainWindow.isFullScreen());
      }
    };
    mainWindow.on('enter-full-screen', sendFullscreenState);
    mainWindow.on('leave-full-screen', sendFullscreenState);
    mainWindow.on('closed', () => { mainWindow = null; });
    await mainWindow.loadURL(`${baseUrl}/`);
    if (!app.isPackaged) {
      setTimeout(async () => {
        try {
          const diagnostics = await mainWindow.webContents.executeJavaScript(`JSON.stringify({
            width: window.innerWidth, height: window.innerHeight, dpr: window.devicePixelRatio,
            screen: [window.screen.width, window.screen.height, window.screen.availWidth, window.screen.availHeight],
            bodyClass: document.body.className, bodyScroll: [document.body.scrollWidth, document.body.scrollHeight],
            shell: (() => { const r = document.querySelector('.shell').getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; })(),
            topbar: (() => { const r = document.querySelector('.topbar').getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; })(),
            tools: (() => { const r = document.querySelector('.top-tools')?.getBoundingClientRect(); return r ? [r.x, r.y, r.width, r.height] : null; })(),
            footer: (() => { const r = document.querySelector('.status-strip')?.getBoundingClientRect(); return r ? [r.x, r.y, r.width, r.height] : null; })(),
            content: (() => { const e = document.querySelector('#content'); const r = e.getBoundingClientRect(); return { rect: [r.x, r.y, r.width, r.height], scrollTop: e.scrollTop, scrollHeight: e.scrollHeight }; })()
          })`);
          fs.writeFileSync(path.join(app.getPath('userData'), 'layout-debug.json'), diagnostics);
        } catch {}
      }, 2500);
    }
  }

  app.whenReady().then(async () => {
    try {
      if (!app.isPackaged) {
        const displayInfo = screen.getAllDisplays().map((display) => ({
          bounds: display.bounds, workArea: display.workArea, size: display.size, scaleFactor: display.scaleFactor,
        }));
        fs.writeFileSync(path.join(app.getPath('userData'), 'display-debug.json'), JSON.stringify(displayInfo, null, 2));
      }
      displayBlocker = powerSaveBlocker.start('prevent-display-sleep');
      // IPTV storage + IPC live entirely in the main process (node:sqlite, no
      // native addon). A failure here must not take down the rest of the TV shell.
      try {
        iptvHost = registerIptvIpc({ app, ipcMain });
      } catch (error) {
        console.error('[iptv] failed to initialise:', error);
        iptvHost = null;
      }
      const baseUrl = await startBackend();
      startGamepadBridge(baseUrl);
      globalShortcut.register('CommandOrControl+Alt+T', toggleTvWindow);
      await createOverlayWindow();
      await createWindow(baseUrl);

      // Continuously remember the most recently used non-TV foreground window
      // (Android TV emulator or game). This makes TV→App restore the right window
      // even if the user has not previously returned from it via the controller.
      if (win32) {
        setInterval(() => {
          try {
            const foreground = win32.getForeground();
            if (foreground && !isOwnWindow(foreground) && win32.isWindow(foreground)
              && win32.isVisible(foreground) && !win32.isMinimized(foreground)) {
              lastExternalWindow = foreground;
            }
          } catch {}
        }, 400);
      }
    } catch (error) {
      console.error(error);
      app.quit();
    }
  });

  app.on('window-all-closed', () => app.quit());

  app.on('before-quit', () => {
    try { iptvHost?.dispose(); } catch {}
    iptvHost = null;
    try { globalShortcut.unregisterAll(); } catch {}
    if (overlayTimer) { clearTimeout(overlayTimer); overlayTimer = null; }
    if (bridgeProcess?.pid) {
      spawnSync('taskkill', ['/pid', String(bridgeProcess.pid), '/T', '/F'], { windowsHide: true, stdio: 'ignore' });
      bridgeProcess = null;
    }
    if (displayBlocker !== null) {
      try { powerSaveBlocker.stop(displayBlocker); } catch {}
      displayBlocker = null;
    }
  });
}
