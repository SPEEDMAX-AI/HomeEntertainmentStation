# v0.1 acceptance run

- ran at (UTC): 2027-01-01T12:07:00Z
- commits: {"HEAD": "e5ed057b196e786dc6029c8449d99a1f98507d17", "origin/dev": "8f83abe1b2985f74f6111b6455da9e3c0533b780", "origin/gpui-shell-v01": "b77dc41232b3d998c1702c7e59cc15bd1bf63baf", "origin/hes-data-layer": "f16e7b2f811bb95a1f72a05ef6938896366e3d28", "origin/main": "4799b979fbca2bd2314e893ab4bc985c1c99e9a8"}
- VM: arch@127.0.0.1:2222
- hub /v1/health: HTTP 200
- shell:first_frame markers: 40
- mpv: /usr/bin/mpv

| # | verdict | slug | owner | first blocker |
|---|---|---|---|---|
| 01 | criteria-tbd | cold-start-home | gpui dev + linux dev | - |
| 02 | criteria-tbd | empty-rows-no-sources | linux dev + ip tv dev + gpui dev | - |
| 03 | criteria-tbd | play-under-2s-continue | linux dev + ip tv dev + gpui dev | - |
| 04 | criteria-tbd | steam-not-installed | linux dev + ip tv dev + gpui dev | - |
| 05 | criteria-tbd | steam-downloading | linux dev + ip tv dev + gpui dev | - |
| 06 | criteria-tbd | kill-hub-keeps-playing | linux dev | - |
| 07 | pass | same-title-two-rows | gpui dev | - |
| 08 | criteria-tbd | restart-rename-identity | ip tv dev + linux dev | - |
| 09 | criteria-tbd | search-cross-source | ip tv dev + linux dev + gpui dev | - |
| 10 | criteria-tbd | no-app-icons-no-password | 全体 | - |
| 11 | criteria-tbd | appearance | gpui dev + linux dev | - |
| 12 | criteria-tbd | plugins | linux dev + gpui dev | - |
| 13 | blocked | sleep-quick-menu | linux dev + gpui dev | logind-suspend |
