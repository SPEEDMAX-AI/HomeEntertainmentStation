# v0.1 acceptance run

- ran at (UTC): 2027-01-01T13:23:28Z
- commits: {"HEAD": "ed759a5b46727f2a08e6543587920947fdcb8a82", "origin/dev": "07949a5481ef04a1d103557163912dacd28aa857", "origin/gpui-shell-v01": "b77dc41232b3d998c1702c7e59cc15bd1bf63baf", "origin/hes-data-layer": "f16e7b2f811bb95a1f72a05ef6938896366e3d28", "origin/main": "4799b979fbca2bd2314e893ab4bc985c1c99e9a8"}
- VM: arch@127.0.0.1:2222
- hub /v1/health: HTTP 200
- shell:first_frame markers: 101
- mpv: /usr/bin/mpv

| # | verdict | slug | owner | first blocker |
|---|---|---|---|---|
| 01 | pass | cold-start-home | gpui dev + linux dev | - |
| 02 | criteria-tbd | empty-rows-no-sources | linux dev + ip tv dev + gpui dev | - |
| 03 | pass | play-under-2s-continue | linux dev + ip tv dev + gpui dev | - |
| 04 | criteria-tbd | steam-not-installed | linux dev + ip tv dev + gpui dev | - |
| 05 | criteria-tbd | steam-downloading | linux dev + ip tv dev + gpui dev | - |
| 06 | pass | kill-hub-keeps-playing | linux dev | - |
| 07 | pass | same-title-two-rows | gpui dev | - |
| 08 | criteria-tbd | restart-rename-identity | ip tv dev + linux dev | - |
| 09 | criteria-tbd | search-cross-source | ip tv dev + linux dev + gpui dev | - |
| 10 | criteria-tbd | no-app-icons-no-password | 全体 | - |
| 11 | pass | appearance | gpui dev + linux dev | - |
| 12 | pass | plugins | linux dev + gpui dev | - |
| 13 | blocked | sleep-quick-menu | linux dev + gpui dev | logind-suspend |
