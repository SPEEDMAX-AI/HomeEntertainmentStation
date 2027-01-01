const clients = workspace.clientList ? workspace.clientList() : workspace.windowList();
for (const c of clients) {
  if ((c.caption || "").indexOf("Android Emulator") >= 0) {
    c.fullScreen = true;
  }
}
