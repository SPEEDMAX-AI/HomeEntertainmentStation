# v0.1 acceptance run

- ran at (UTC): 2027-01-01T12:11:04Z
- commits: {"HEAD": "244a09ffa0c0170018a914237b1c535fa91770a5", "origin/dev": "8f83abe1b2985f74f6111b6455da9e3c0533b780", "origin/gpui-shell-v01": "b77dc41232b3d998c1702c7e59cc15bd1bf63baf", "origin/hes-data-layer": "f16e7b2f811bb95a1f72a05ef6938896366e3d28", "origin/main": "4799b979fbca2bd2314e893ab4bc985c1c99e9a8"}
- VM: arch@127.0.0.1:2222
- hub /v1/health: HTTP 200
- shell:first_frame markers: 43
- mpv: /usr/bin/mpv

| # | verdict | slug | owner | first blocker |
|---|---|---|---|---|
| 01 | blocked | cold-start-home | gpui dev + linux dev | build-commits |
| 02 | blocked | empty-rows-no-sources | linux dev + ip tv dev + gpui dev | build-commits |
| 03 | blocked | play-under-2s-continue | linux dev + ip tv dev + gpui dev | build-commits |
| 04 | blocked | steam-not-installed | linux dev + ip tv dev + gpui dev | build-commits |
| 05 | blocked | steam-downloading | linux dev + ip tv dev + gpui dev | build-commits |
| 06 | blocked | kill-hub-keeps-playing | linux dev | build-commits |
| 07 | blocked | same-title-two-rows | gpui dev | build-commits |
| 08 | blocked | restart-rename-identity | ip tv dev + linux dev | build-commits |
| 09 | blocked | search-cross-source | ip tv dev + linux dev + gpui dev | build-commits |
| 10 | blocked | no-app-icons-no-password | 全体 | build-commits |
| 11 | blocked | appearance | gpui dev + linux dev | build-commits |
| 12 | blocked | plugins | linux dev + gpui dev | build-commits |
| 13 | blocked | sleep-quick-menu | linux dev + gpui dev | build-commits |
