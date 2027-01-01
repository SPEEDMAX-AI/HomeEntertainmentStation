#!/bin/bash
DB="$HOME/.local/share/Relay TV/iptv.db"
echo "=== before"
sqlite3 "$DB" < "$HOME/iptv-check.sql"
echo "=== channel hosts"
sqlite3 "$DB" "select url from channels;" | sed -E 's#^[a-zA-Z]+://##; s#/.*##' | sort | uniq -c | sort -rn | head -10