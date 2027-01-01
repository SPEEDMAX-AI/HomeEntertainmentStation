# v0.1 acceptance run

- ran at (UTC): 2027-01-01T11:18:16Z
- commits: {"HEAD": "23111db1fbf6f6ac450e13547b80c908d853208a", "origin/dev": "a2574c1433ba601f381405096c37a68b7fdff389", "origin/gpui-shell-v01": "7ff386ca266e8304945df1c3cbb94af500c574cb", "origin/hes-data-layer": "f16e7b2f811bb95a1f72a05ef6938896366e3d28", "origin/main": "4799b979fbca2bd2314e893ab4bc985c1c99e9a8"}
- VM: arch@127.0.0.1:2222
- hub /v1/health: HTTP 200
- shell:first_frame markers: 0
- mpv: /usr/bin/mpv

| # | verdict | slug | owner | first blocker |
|---|---|---|---|---|
| 01 | blocked | cold-start-home | gpui dev + linux dev | v0.1-shell |
| 02 | blocked | empty-rows-no-sources | linux dev + ip tv dev + gpui dev | v0.1-shell |
| 03 | blocked | play-under-2s-continue | linux dev + ip tv dev + gpui dev | v0.1-shell |
| 04 | blocked | steam-not-installed | linux dev + ip tv dev + gpui dev | v0.1-shell |
| 05 | blocked | steam-downloading | linux dev + ip tv dev + gpui dev | v0.1-shell |
| 06 | blocked | kill-hub-keeps-playing | linux dev | v0.1-shell |
| 07 | blocked | same-title-two-rows | gpui dev | v0.1-shell |
| 08 | blocked | restart-rename-identity | ip tv dev + linux dev | v0.1-shell |
| 09 | blocked | search-cross-source | ip tv dev + linux dev + gpui dev | v0.1-shell |
| 10 | blocked | no-app-icons-no-password | 全体 | v0.1-shell |
| 11 | blocked | appearance | gpui dev + linux dev | v0.1-shell |
| 12 | blocked | plugins | linux dev + gpui dev | v0.1-shell |
