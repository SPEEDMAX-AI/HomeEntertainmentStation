# v0.1 acceptance run

- ran at (UTC): 2027-01-01T11:24:55Z
- commits: {"HEAD": "c93d074583a6179268f8ef049d4a27573d221dac", "origin/dev": "696ae47da96d5527b800e4f0b81020e319c18cc4", "origin/gpui-shell-v01": "95eac9771ad933a2d3f9018c70cdab86c0d79acf", "origin/hes-data-layer": "f16e7b2f811bb95a1f72a05ef6938896366e3d28", "origin/main": "4799b979fbca2bd2314e893ab4bc985c1c99e9a8"}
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
