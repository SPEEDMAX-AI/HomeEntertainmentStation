const { app, BrowserWindow } = require('electron');
const fs = require('node:fs');
const path = require('node:path');

app.whenReady().then(async () => {
  const win = new BrowserWindow({
    width: 1920,
    height: 1080,
    useContentSize: true,
    show: false,
    frame: false,
    backgroundColor: '#0b0b0c',
  });
  await win.loadURL('http://127.0.0.1:4173/');
  win.webContents.debugger.attach('1.3');
  await win.webContents.debugger.sendCommand('Emulation.setDeviceMetricsOverride', {
    width: 1920,
    height: 1080,
    deviceScaleFactor: 2,
    mobile: false,
  });
  await win.webContents.executeJavaScript(
    "document.querySelector('.shell')?.style.setProperty('display','none');" +
    "document.body.style.background='#000';"
  );
  await new Promise((resolve) => setTimeout(resolve, 900));
  const image = await win.webContents.capturePage();
  const png = image.toPNG();
  const out = path.join(__dirname, '..', 'assets', 'mosaic.png');
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, png);
  console.log('wrote', out, png.length, image.getSize());
  app.quit();
});
