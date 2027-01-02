# R4 #45 / #46 — ledger: the letter placeholder cards and the duplicate cards

QA ledger for the two rows the architect opened from the user's read of `shots-v2`. **Snapshot:
the `vm-qa` hub DB on the `a4c8e2c` install (startup rescan done), taken read-only before the
one-source cleanup** (Jellyfin's `QA Movies`/`QA Shows` libraries deleted and
`qa-library-movies` / `-shows` removed right after this read). The `shots-v2` screenshots that
opened the rows were taken on the previous install (`387ccb3`), so card membership differs a
little; the shape below is what the DB says.

## R4 #45 — letter placeholder cards: whose card, which source

**None of the placeholder cards is a QA-library item.** Every `qa-library-*` row carries poster
and overview (`qa-library-movies` 40/40, `-shows` episodes 46/46 and series 3/3, `-music` 6+6+71,
`-photos` 4+40, `-podcasts` 3/3 + 10/10, `-live` 40 channels — live has no poster field by
design). The placeholders belong to sources that have no art for the card.

### The cards in the two `shots-v2` frames

| letter | card | item id | source | kind | poster | overview |
|---|---|---|---|---|---|---|
| `I` | `'I escaped': Americans arrive in Miami…` | `c512de6c…` | `android-tv:tv-avd` | episode | no | no |
| `A` | `Americans stuck in Cuba speak out` | `0662a450…` | `android-tv:tv-avd` | episode | no | no |
| `C` | `Chopin - Ballades and Impromptus` (the placeholder copy) | — | `emby` | album | no | yes |
| `C` | `Chopin - Nocturnes` (the placeholder copy) | — | `emby` | album | no | yes |
| (empty bar) | `HDMI 1`, `HDMI 2` | — | `inputs:self` | inputSource | no (by design) | no |
| `查` | **`查看全部`** — the view-all card of the `all` row | — | — | — | — | — |

The `查` card is the `查看全部` view-all card, **not an item** — it was read as one of the
placeholders, so it is called out here. The doubled photo albums and music albums in the home
frame (`camden-market`, `flower-garden-kromeriz`, `Chopin - …`) are the R4 #46 case — one copy
per source — and only the `emby` copy is the one without its cover.

### Every poster-less non-live row in the DB (55)

| source | kind | rows | what they are | poster | overview |
|---|---|---|---|---|---|
| `android-tv:tv-avd` | episode | **21** | the AVD device's news feed; the source is in `error` (connection refused), so these are stale rows | 0/21 | 0/21 |
| `emby` | song | 15 | old fixture Chopin tracks | 0/15 | 15/15 |
| `emby` | movie | 4 | `Backyard Friends`, `Mountain Crossing`, `Rooftop Lab`, `The Island` — old fixture library | 0/4 | — |
| `emby` | album | 2 | `Chopin - Ballades and Impromptus`, `Chopin - Nocturnes` | 0/2 | yes |
| `inputs:self` | inputSource | 2 | `HDMI 1`, `HDMI 2` — no art by design | — | — |
| `retro-probe` | game | 2 | `Test Disc`, `Test Game` — QA probe fixture | 0/2 | — |
| `src_8a9f0731` | game | 3 | `QA Downloading Game`, `QA Installed Game`, `QA Uninstalled Game` — v0.2 fixture source | 0/3 | — |
| `src_19cf5140` | movie | 1 | `Broken Clip` — QA fixture | 0/1 | — |
| `src_b96034e4` | movie | 1 | `Sample` (`f8300631-238a-40a1-a49d-2e9304fcaf57`) — v0.2 fixture | 0/1 | — |

**Live rows are poster-less by construction** (the `live` kind has no poster field; channel logos
are `tvg-logo` URLs): `qa-library-live` 40, `src_722a66d4` 1000, `src_05a184e1` 25,
`src_f9996d67` 25, `src_c1e6a460` 2, `src_42ad3753` 1, `src_e71502c6` 1, `src_e99b0fad` 1 — one
line, not a list of misses.

### The three buckets the row asked for

- **Real library items without art: none.** Every `qa-library-*` item except the 40 live channels
  has a poster; the live channels have no poster field.
- **Old fixture rows (observation, not a defect by itself):** the `emby` album/song/movie rows,
  the `src_*` games/movie, `retro-probe`, and the stale `src_*` live sources above — all v0.2
  windows' fixture sources still in the store. They are what mixes extra cards into the `all`
  wall (`All 337`).
- **The one row that is neither old fixture nor library: `android-tv:tv-avd` — 21 episodes, none
  with a poster, none with an overview** (count verified as 21/21/21; an earlier `17` was a
  `limit` cut). They are the `I` / `A` placeholder cards in the shot. The phone/TV device source
  is in `error` and its rows stay on the wall (that is G5's designed behaviour: offline keeps
  the cards), so the question for the hub / Android-TV lines is whether device episodes should
  carry the device artwork like the `G1`/`O-15` items, or stay out of the `all` wall while the
  device answers nothing.

## R4 #46 — duplicate titles on the wall: which source each one is

| title | n | sources |
|---|---|---|
| `Aakasamlo Oka Tara` | 3 | `qa-library-movies`/movie · `emby`/movie · `jellyfin`/movie |
| `A Total Cat Person` | 3 | `qa-library-shows`/episode · `emby`/episode · `jellyfin`/episode |
| `Chopin - Nocturnes` | 2 | `emby`/album · `jellyfin`/album |
| `camden-market` | 2 | `emby`/photo · `jellyfin`/photo |
| `A Hundred Bucks Says You` | — | not an item any more: the recent-catalogue rebuild renamed that episode to `A Hundred Bucks Says You Won't` |
| `Americans stuck in Cuba` | — | not an item any more: it was an `android-tv:tv-avd` episode (the `A` placeholder above) |

- Every title that appears twice or three times is **the same library registered under several
  sources** (`emby`, `jellyfin`, and the folder source `qa-library-*`) — one card per source
  under the current VM configuration, not a hub de-duplication bug.
- **Within one source there is exactly one duplicate, flagged separately as asked:**
  `src_b96034e4` → `Caminandes Llama Drama` ×2 — ids
  `61ce1e78-53d1-41c0-8b41-dc3462d7f236` and `3aefe35d-5340-4757-b9a0-40f2877d12e7`. That source is
  an old v0.2 fixture folder, not the QA library; it is a defect if that source stays registered.
- `All 337` is `library items × sources` + old fixture rows, not a product number — the same
  sentence is in `README.md` next to the shot.

## How this was read (read-only)

```sql
-- 1) every poster-less item with its source
select id, source_id, kind, title,
       case when overview is null or overview = '' then 0 else 1 end as has_overview
from items where artwork_poster is null or artwork_poster = ''
order by source_id, kind, title;

-- 2) poster-less counts by source / kind (kind is stored as a JSON string, so compare with like)
select source_id, kind, count(*) from items
where artwork_poster is null or artwork_poster = '' group by 1, 2 order by 1, 2;

-- 3) duplicate titles and their sources
select title, count(*) n, group_concat(source_id || '/' || kind, ' | ')
from items group by title having n > 1 order by n desc, title;

-- 4) duplicates inside one source
select source_id, title, count(*) n, group_concat(id, ' | ')
from items group by 1, 2 having n > 1 order by n desc, 2;
```

`kind` carries its JSON quotes in the DB (`"live"`, `"episode"`), so filter with `like '%episode%'`,
not `in ('episode')`. No VM state was changed for this ledger (sqlite opened `mode=ro`).

## After the one-source cleanup and the `hub.db` reset

The cleanup the manager ordered (one source per media type, then a fresh `hub.db` — option b)
replaces the snapshot above. The two readings must not be mixed:

| | post-cleanup, pre-reset | post-reset (`a4c8e2c`) | post-reset (`f5b603c`) |
|---|---|---|---|
| `GET /v1/items/all/children` | 244 | **107** | **61** |
| composition | — | emby 103, steam 4 | movie 54, series 3, game 4 (emby 57 + steam 4) |
| episodes on the wall | — | 46 | **0** (R4 #44) |
| duplicate titles among those cards | — | **0** | **0** |
| `group by title` over `items` | 157 | not re-read | not re-read |

The 107 → 61 drop between the two reset readings is the **R4 #44** fix in `f5b603c` (series-owned
episodes off the `all` wall): the 46 episodes the wall used to carry are exactly the difference,
and movies / series / games are unchanged. The wall the re-shoot reads is the 61-card one.

The drop 337 → 244 came from deleting Jellyfin's `QA Movies`/`QA Shows` libraries, **not** from
the removed folder rows: `DELETE /v1/sources/<id>` marks the source `disabled`, and its rows stay
in `items` by contract — `hes-store/src/repo.rs::items_for_home` filters
`IFNULL(s.enabled, 1) = 1`, with the comment *"items of a disabled source stay in the database
(and keep their progress) but leave the home screen: 'remove source' means stop scanning, not
delete"* (WIRE-V0.1 §7). So a `group by title` over the DB keeps counting the disabled rows
(157) while the **wall** the user sees is built from `/v1/home` and had already dropped them.

That is why the earlier "157 duplicates remain" note is a **DB count, not a wall count**, and why
"purge a disabled source's items" was the wrong ask — the contract keeps those rows on purpose.
On the reset DB the wall carries no duplicate title at all. The remaining duplicate sources
(`emby` vs `jellyfin`) were removed by deleting Jellyfin's libraries; the cross-source merge is
R6 #2, and the one genuine within-source duplicate (`Caminandes Llama Drama` ×2 in
`src_b96034e4`) is R4 #50.

**Still open on the reset DB (`95e1daf`) — the same 4 + 2 placeholders:** the four personal-video
clips got 2:3 posters (`media-outputs.tsv` folders + `posterfrom:`) and Emby rescanned → `emby`
movies 54/54 with poster; the **two old Emby fixture albums** (`Chopin - Ballades and Impromptus`,
`Chopin - Nocturnes`) still draw `C` placeholders on the home music rows — their 600×600
`cover.jpg` + `folder.jpg` are already in the fixture and Emby 4.10 reports no image for them
(`jellyfin.rs`: `/Items/<albumId>/Images/Primary` → 404 on that bench), so the fix there is to drop
the Emby `Music` library, not another cover file. Detail: `R4-joint-check.md` §0.
