# Writing a plugin for the hub (v0.1)

A plugin is **data, not code**: a folder with a manifest and a declarative JSON view tree.
There is no plugin process, so a broken plugin can never interrupt playback or take the
home screen down — the hub draws the broken block as "unavailable" instead (CONTRACT 1.7,
D6). That is also why nothing in this document can start a process, touch the network or
write progress.

Two shipped examples live next to this file:

```
examples/reminders/     a widget that reads its own data.json   (provides: widget, data)
examples/library-tab/   a tab with a static tree                (provides: tab)
```

## 1. Where a plugin lives

```
<hub data dir>/plugins/<id>/
  manifest.json          required
  view.widget.json       required when provides includes "widget"
  view.tab.json          required when provides includes "tab"
  data.json              optional, only readable with the "data" permission
```

The default data dir is `~/.local/share/hes` (see `hub.toml`'s `data_dir`), so a plugin at
`~/.local/share/hes/plugins/reminders/` is picked up on the next hub start.

**The directory name must equal the manifest `id`** — otherwise the hub skips it (two folders
claiming the same id is a bug, not a feature).

```sh
# install the shipped examples into the hub's data dir
mkdir -p ~/.local/share/hes/plugins
cp -r apps/hub/plugins/examples/reminders   ~/.local/share/hes/plugins/
cp -r apps/hub/plugins/examples/library-tab ~/.local/share/hes/plugins/
systemctl --user restart hes-hub     # or kill + start the hub
curl -s http://127.0.0.1:8787/v1/plugins
```

Installing = dropping the folder. A valid manifest is **enabled by default**; turning it off
in Settings only flips a flag (`<data_dir>/plugin-state.json`) and leaves the files alone.
Removing the folder uninstalls it.

## 2. `manifest.json`

```json
{
  "id": "reminders",
  "title": "Reminders",
  "provides": ["widget"],
  "permissions": ["display", "data"]
}
```

| field | values | meaning |
|---|---|---|
| `id` | `[a-z0-9-]+`, same as the folder | stable key; the shell keys focus and Settings rows by it |
| `title` | string | shown in the tab bar / widget header / Settings |
| `provides` | array of `tab`, `widget` | a plugin may provide both; empty array is rejected |
| `permissions` | array of `display`, `data`, `read-library`, `read-games` | whitelist; anything not declared is not available to the plugin |

- `display` — the tree is rendered as written.
- `data` — the hub reads `<plugin>/data.json` and fills `{{key}}` placeholders (see §4).
- `read-library` / `read-games` — reserved for list data in a later version; v0.1 renders only
  what is in the view file.

## 3. View files: `view.tab.json` / `view.widget.json`

```json
{ "title": "Reminders", "root": { "type": "row", "children": [ … ] } }
```

`title` is optional (the manifest title is used when absent). `root` is one node.

### Node types (exactly these seven)

Every node is an object with a `type` field. **Missing `type` or an unknown `type` makes the
whole view invalid** — the shell shows that plugin as unavailable, so check your JSON.

| `type` | fields | notes |
|---|---|---|
| `text` | `text: string`, `style?: "body" \| "title" \| "caption"` | default style `body` |
| `row` | `children: [node]`, `gap?: number` | horizontal container |
| `column` | `children: [node]`, `gap?: number` | vertical container; this is what a tab page usually is |
| `list` | `children: [node]`, `direction?: "horizontal" \| "vertical"` | default `horizontal` |
| `image` | `src: string`, `fit?: "cover" \| "contain"` | `src` is a hub path (`/v1/...`) or an allowed absolute URL |
| `badge` | `text: string`, `tone?: "neutral" \| "info" \| "ok" \| "warn" \| "error"` | small label |
| `action` | `id: string`, `label: string`, `focusable?: boolean` | something the user can confirm; `id` is sent back by the shell |

Rules the host enforces / the shell relies on:

- **A widget must stay within one row of height.** Keep it a single `row` (or a small
  `column`); the content rows of the home screen are never pushed away.
- **Focus order is the host's**, not yours: you only mark which nodes may be focused
  (`focusable: true` on an `action`). The initial focus is always the first content card,
  never your tab or widget.
- A tab's page is the whole screen: the shell draws your tree below the tab bar.
- A plugin cannot add an app icon grid, launch anything, write progress or favourites, open
  the network, or read files other than its own `data.json`.

## 4. `data.json` and `{{key}}` (permission `data`)

Put a flat JSON object in `data.json`:

```json
{ "next": "Take the bins out", "count": 3 }
```

and reference its top-level keys from any `text`, `badge` or `action.label`:

```json
{ "type": "text", "text": "Next up: {{next}}" }
{ "type": "badge", "text": "{{count}} more" }
```

- Strings, numbers and booleans are substituted (as text).
- An unknown key, a missing `data.json`, or a plugin without the `data` permission leaves the
  `{{key}}` placeholder visible — that is deliberate, it makes the mistake obvious instead of
  drawing an empty line.
- Image `src` is never substituted.

## 5. Where the user sees it

- `provides: ["tab"]` → a new entry in the top bar; selecting it shows your tree. With no
  enabled tab plugins the tab bar does not exist at all.
- `provides: ["widget"]` → one block on the home screen, above the content rows, at most one
  row high. A widget with nothing to show should simply not be shipped (v0.1 has no
  conditional rendering).
- Settings → Plugins lists every installed plugin with an on/off toggle
  (`PUT /v1/plugins/<id>` `{"enabled": false}`). Turning it off removes the tab and the
  widget on the next refresh; the files stay.

## 6. Checking your plugin by hand

```sh
# the manifest and tree the hub actually parsed
curl -s http://127.0.0.1:8787/v1/plugins | python3 -m json.tool
curl -s 'http://127.0.0.1:8787/v1/plugins/reminders/view?surface=widget' | python3 -m json.tool
# after enabling/adding something, the home snapshot lists the widget/tab ids
curl -s http://127.0.0.1:8787/v1/home | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d["widgets"], d["tabs"])'
```

`unavailable` in the view response tells you why a block is not rendered (missing view file,
invalid JSON, missing `type`). Fix the file and restart the hub — there is no reload endpoint.
