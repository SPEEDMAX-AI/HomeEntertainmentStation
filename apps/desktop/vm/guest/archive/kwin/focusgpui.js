const wins = workspace.windowList();
let target = null;
for (const w of wins) {
  const rc = (w.resourceClass || "") + (w.caption || "");
  if (rc.indexOf("plasmashell") >= 0 || rc.indexOf("Emulator") >= 0) continue;
  if (w.width === 1600 || (w.resourceClass || "") === "") target = w;
}
for (const w of wins) {
  const rc = (w.resourceClass || "") + (w.caption || "");
  if (w !== target && w.dock !== true && rc.indexOf("plasmashell") < 0) { w.minimized = true; }
}
if (target) { target.minimized = false; workspace.activeWindow = target; console.log("FOCUSED gpui " + target.width + "x" + target.height); } else { console.log("FOCUSED none"); }
