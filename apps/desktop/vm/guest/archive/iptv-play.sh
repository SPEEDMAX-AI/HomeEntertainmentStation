#!/bin/bash
echo "=== CDN direct tests"
for u in "https://live.zohi.tv/video/s10001-fztv-4/index.m3u8" "https://english-livebkali.cgtn.com/live/doccgtn.m3u8" "https://live.lytv.com.cn/live/LYTV2.m3u8"; do
  code=$(curl -s -m 10 -o /dev/null -w "%{http_code}" -A "Mozilla/5.0" "$u")
  echo "$code  $u"
done
echo "=== relay test (should timeout)"
curl -s -m 6 -o /dev/null -w "%{http_code} relay\n" "http://47.102.23.197:1905/assets/announcement.mp4"
echo "=== ffprobe sample CDN"
timeout 20 ffprobe -v error -show_entries stream=codec_name,width,height -of default=nw=1 "https://live.zohi.tv/video/s10001-fztv-4/index.m3u8" 2>&1 | head -8