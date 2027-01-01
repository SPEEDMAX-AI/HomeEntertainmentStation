#!/bin/bash
DB="$HOME/.local/share/Relay TV/iptv.db"
echo "=== non-relay channels (CDN direct)"
sqlite3 "$DB" "select name, url from channels where url not like '%47.102.23.197%' limit 6;"
echo "=== relay channels sample"
sqlite3 "$DB" "select name, url from channels where url like '%47.102.23.197%' limit 3;"