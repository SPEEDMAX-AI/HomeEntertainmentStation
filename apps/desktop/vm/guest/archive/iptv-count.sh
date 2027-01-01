#!/bin/bash
DB="$HOME/.local/share/Relay TV/iptv.db"
sqlite3 "$DB" "select 'channels', count(*) from channels; select 'programs', count(*) from epg_programs; select 'playlist', url from playlists;"