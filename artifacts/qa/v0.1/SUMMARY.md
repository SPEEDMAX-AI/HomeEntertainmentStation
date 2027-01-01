# v0.1 acceptance run

- ran at (UTC): 2027-01-01T13:52:23Z
- commits: {"HEAD": "3fe1b03161395db8b8701d126277db10ab660c28", "origin/dev": "4e6250afa45b83c4af4c7ea4a4c863005e3e6d5b", "origin/gpui-shell-v01": "d6a94f7fd81a5eaee2d3696baa4bf6da12409cc0", "origin/hes-data-layer": "f16e7b2f811bb95a1f72a05ef6938896366e3d28", "origin/main": "4799b979fbca2bd2314e893ab4bc985c1c99e9a8"}
- VM: arch@127.0.0.1:2222
- hub /v1/health: HTTP 200
- shell:first_frame markers: 130
- mpv: /usr/bin/mpv

| # | verdict | slug | owner | first blocker |
|---|---|---|---|---|
| 01 | pass | cold-start-home | gpui dev + linux dev | - |
| 02 | pass | empty-rows-no-sources | linux dev + ip tv dev + gpui dev | - |
| 03 | pass | play-under-2s-continue | linux dev + ip tv dev + gpui dev | - |
| 04 | pass | steam-not-installed | linux dev + ip tv dev + gpui dev | - |
| 05 | pass | steam-downloading | linux dev + ip tv dev + gpui dev | - |
| 06 | pass | kill-hub-keeps-playing | linux dev | - |
| 07 | pass | same-title-two-rows | gpui dev | - |
| 08 | pass | restart-rename-identity | ip tv dev + linux dev | - |
| 09 | pass | search-cross-source | ip tv dev + linux dev + gpui dev | - |
| 10 | pass | no-app-icons-no-password | 全体 | - |
| 11 | pass | appearance | gpui dev + linux dev | - |
| 12 | pass | plugins | linux dev + gpui dev | - |
| 13 | blocked | sleep-quick-menu | linux dev + gpui dev | logind-suspend |
