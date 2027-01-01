#!/bin/bash
DB="$HOME/.local/share/Relay TV/iptv.db"
echo "=== groups containing CDN-direct channels"
sqlite3 "$DB" "select group_name, count(*) from channels where url not like '%47.102.23.197%' group by group_name order by 2 desc;"
echo "=== sample names"
sqlite3 "$DB" "select group_name, name from channels where url not like '%47.102.23.197%' limit 25;"