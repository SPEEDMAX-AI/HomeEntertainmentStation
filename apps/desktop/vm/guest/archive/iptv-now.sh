#!/bin/bash
DB="$HOME/.local/share/Relay TV/iptv.db"
echo "=== manifest status"
curl -s -m 15 -o /tmp/m3u.txt -w "m3u http=%{http_code} bytes=%{size_download}\n" "http://47.102.23.197:1905/interface.m3u?relay=2"
grep -c "^#EXTINF" /tmp/m3u.txt
echo "=== our db CCTV5 / CCTV1 urls"
sqlite3 "$DB" "select name, group_name, url from channels where name like '%CCTV5%' or name like '%CCTV1%' limit 6;"
echo "=== sample relay urls shape"
sqlite3 "$DB" "select url from channels where url like '%47.102.23.197%' limit 5;"