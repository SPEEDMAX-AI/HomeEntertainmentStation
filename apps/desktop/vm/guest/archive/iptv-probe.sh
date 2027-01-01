#!/bin/bash
U="http://47.102.23.197:1905/proxy/641886683.m3u8"
echo "=== curl proxy m3u8"
curl -s -m 12 -w "\nhttp=%{http_code} bytes=%{size_download}\n" "$U" | head -12
echo "=== ffprobe proxy"
timeout 25 ffprobe -v error -show_entries stream=codec_name,width,height -of default=nw=1 "$U" 2>&1 | head -8
echo "=== ffmpeg decode 3s"
timeout 25 ffmpeg -v error -t 3 -i "$U" -f null - 2>&1 | tail -5; echo "ffmpeg exit=$?"