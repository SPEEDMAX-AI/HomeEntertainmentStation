#!/bin/bash
set -e
DB="$HOME/.local/share/Relay TV/iptv.db"
OLD="8.133.239.39"
NEW="47.102.23.197"
cp "$DB" "$DB.bak-$(date +%s)"
sqlite3 "$DB" <<SQL
update playlists set url = replace(url, '$OLD', '$NEW'), epg_url = replace(epg_url, '$OLD', '$NEW'), updated_at = CAST(strftime('%s','now') AS INTEGER) * 1000 where url like '%$OLD%' or epg_url like '%$OLD%';
update channels set url = replace(url, '$OLD', '$NEW') where url like '%$OLD%';
update epg_channels set icon_url = replace(icon_url, '$OLD', '$NEW') where icon_url like '%$OLD%';
SQL
echo "=== after"
sqlite3 "$DB" "select id,name,url,epg_url from playlists;"
sqlite3 "$DB" "select 'old left', count(*) from channels where url like '%$OLD%';"
sqlite3 "$DB" "select 'new count', count(*) from channels where url like '%$NEW%';"