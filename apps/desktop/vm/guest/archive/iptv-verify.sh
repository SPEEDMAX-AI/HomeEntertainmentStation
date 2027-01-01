#!/bin/bash
DB="$HOME/.local/share/Relay TV/iptv.db"
echo "=== epg_channels columns"
sqlite3 "$DB" "pragma table_info(epg_channels);" | cut -d'|' -f2 | tr '\n' ' '
echo
echo "=== playlists"
sqlite3 "$DB" "select id,name,url,epg_url from playlists;"
echo "=== old left in channels"
sqlite3 "$DB" "select count(*) from channels where url like '%8.133.239.39%';"
echo "=== new in channels"
sqlite3 "$DB" "select count(*) from channels where url like '%47.102.23.197%';"
echo "=== old anywhere else"
sqlite3 "$DB" "select count(*) from epg_channels where cast((select group_concat(name) from pragma_table_info('epg_channels')) as text) like '%8.133.239.39%';"