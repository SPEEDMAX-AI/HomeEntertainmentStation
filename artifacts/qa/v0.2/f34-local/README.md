# F-34: screen 52 over Content sources (local shot, gpui dev)

**Not VM acceptance evidence.** Taken on my own Windows box against a local dev `hes-hub`
(temp data dir, one live source whose m3u was moved away so it sits in `state: "error"` with
`error: { title, body, action }`). QA's R3/R5 on the Arch VM is the real evidence.

| file | what it shows |
| --- | --- |
| `52-on-content-sources.png` | 07 Content sources with the hub's own `title` (`Live source is not answering`) and `body` over a dimmed page, red `!`, the row reading `Error` still behind it |
| `after-try-again.png` | after `OK` (`Try again`): the dialog is gone and the page underneath never moved - focus is still on the same row |

What proves `Try again` reached the hub: its log, running with `RUST_LOG` at info:

```
00:55:02.897  WARN %message source=src_f970d5d5 connector=live   <- start-up scan
00:55:12.629  WARN %message source=src_f970d5d5 connector=live   <- POST /v1/sources/src_f970d5d5/refresh
```

The second line is the refresh the dialog sent (10 s after the first, right when OK was pressed);
the source is still broken, so it stays in `state: "error"` and the next visit to 07 raises 52
again.

No `shell:focus` line came out of the dialog - it is an overlay, so the focus never moved.

**Caveat about this machine:** the dialog looks pushed to the right and clipped. That is the
same DPI offset that pushes the lock screen off-centre here (the app's viewport is wider than
the physical window on this box); it is not the layout. Centring has to be judged on the VM.