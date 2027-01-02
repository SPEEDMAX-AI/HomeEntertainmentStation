# Headless criteria set on `dev` `197cea3` — triage of the 7 failures

Run: `python3 ~/hes-dev-src/qa/v02/api/run.py --hub-bin ~/.local/bin/hes-hub` on `vm-qa`,
2027-01-02 04:12–04:13Z. Result: **18 / 25 passed**. Full output in `headless-197cea3.log`,
machine-readable in `headless-197cea3.json`.

This set had **never been executed against a real hub** before this round, so a failure is not
automatically a product defect. Each failure below was investigated; **all seven are in
`qa/v02/api/` (checks/harness), none in `apps/**`**. Reproduced ones are marked.

---

## `G1` — owners: ip tv dev + linux dev

> home items from android-tv:tv-headless = ['Headless Bad Package', 'Headless Continue One',
> 'Headless Continue One'], the fake TV reported ['Headless Bad Package', 'Headless Continue One']

**Check bug.** `checks.py:63 _all_items()` concatenates every row's items and never dedupes by
item id, and a device item legitimately appears in two rows — 继续看 (`continue`) and 全部
(`all`). The same card is therefore counted twice. Fix: dedupe by `item["id"]` (or compare sets
of ids) before asserting on titles.

## `O-15` — owners: linux dev + ip tv dev

> anonymous GET of the proxied cover -> 404

**Harness bug** (crash inside the fake device). Re-run with `--only O-15 --keep` printed:

```
File ".../qa/v02/api/harness.py", line 222, in do_GET
    self._send(200, self.JPEG, "image/jpeg")
AttributeError: 'Handler' object has no attribute 'JPEG'
```

`JPEG` is a class attribute of `FakeDevice` (`harness.py:184`), not of the nested `Handler`
class, so the asset endpoint raises before writing a byte. The hub's own log confirms it never
got the image:

```
WARN device image not available error=http://127.0.0.1:59005/v1/assets/cover.jpg:
     Network Error: Unexpected EOF source=android-tv:tv-headless
```

So the hub proxy correctly 404s. Fix: `device.JPEG` (or bind `JPEG` on `Handler`).

## `G4` — owners: linux dev + ip tv dev · `G5` — owners: linux dev

> android-tv:tv-headless never reached ['error']; last seen {… 'state': 'active', … 'itemCount': 2}

**Harness bug** — `FakeDevice.stop()` does not make the TV vanish for a client that already has
a connection open. The handler sets `protocol_version = "HTTP/1.1"` (keep-alive) and
`stop()` only calls `shutdown()` + `server_close()`, which close the **listening** socket; the
running handler thread keeps serving the existing connection.

Reproduced on the VM against `harness.FakeDevice` directly:

```
# new connection after stop()
after-stop: URLError [Errno 111] Connection refused        # <- a fresh connect IS refused
# connection opened before stop(), reused after stop()
open keep-alive connection: HTTP 200
SAME connection after stop(): HTTP 200  <-- keep-alive survived stop()
```

The hub's log shows the refresh that `G4` triggers succeeding, which is the *correct*
behaviour given the device was still answering on the old connection:

```
04:16:26.661  source refreshed source=android-tv:tv-headless inserted=2 …
04:16:27.757  source refreshed source=android-tv:tv-headless inserted=0 updated=2 …
```

`G5` fails for the same reason (`_wait_state(..., {"error"})` also times out).
Fix: make `stop()` reset established connections too (e.g. track the request sockets and
close them, or send `Connection: close` / use `HTTP/1.0` in the fake device).

## `O-14` — owners: linux dev

> search 'Blender' returns 2 series cards (…); the two folder sources point at the same show
> and must collapse to one card

**Fixture/check bug — it asserts the opposite of the documented fix.** §13 records the O-14
fix as: the folder series container key became **`series:` + the absolute directory**, so two
sources that resolve to the **same directory** share one series entry. Its re-test wording is
“与扫描顺序无关（两个源指同一目录时也只一张）”.

The harness (`write_fixtures`, `harness.py:81`) puts the show in two **different** directories:
`media/movies/Blender Shorts/` and `media/series/Blender Shorts/`. Different directory →
different container key → two series cards is what the fix is specified to produce.

Observed via `/v1/search?q=Blender` on the kept hub:

```
series | Blender Shorts | folder | 13205f65-…
series | Blender Shorts | folder | 1704a147-…
episode × 4 (S01E01..E04)
```

Fix: point both sources at the same directory (or point two sources at one directory) to test
the criterion as written.

## `progress` — owners: linux dev

> the movie 'Sample' is not on the home screen: [ … ]

**Check bug.** The check resolves the item with `_find(_all_items(ctx), "Sample")`, i.e. it
assumes the movie is on the home screen. The 全部 row is capped — measured on the kept hub:

```
continue items 1 total 1
…
all      items 12 total 17        <- 12 of 17 items are shown
```

With the headless fixture set (17 items) `Sample` falls outside the first 12. It is not a
missing item. Fix: resolve `Sample` through `/v1/search` or use the id returned by the folder
source rather than assuming home shows it.

## `R3` — owners: linux dev + ip tv dev

> error.title = 'Emby isn’t set up yet', expected 'Emby' + ' is not answering'

**Fixture bug.** `harness.write_config()` declares the dead Emby source with `location` only
and **no `options`**:

```toml
[[sources]]
id = "emby-dead"
connector = "emby"
location = "http://127.0.0.1:{dead_port}"
```

Per `apps/hub/deploy/testbeds/README.md`, a remote-library source declared **without
credentials** is a **configuration** error — `error.title` `<name> isn’t set up yet`, **no**
`action` — and not an outage (`<name> is not answering` + `Try again`). The hub produced
exactly the configuration wording, which is correct. Note the `steam-config` check in the same
set asserts precisely that distinction and passed.

Fix: give `emby-dead` `options = { username = "…", password = "…" }` so it is *configured*
but unreachable.
