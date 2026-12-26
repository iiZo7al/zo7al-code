#!/bin/bash
# renders the ad: two languages, wide and tall, with its sound, into out/
cd "$(dirname "$0")"; mkdir -p out; node sound.mjs >/dev/null
for id in Wide-ar Wide-en Tall-ar Tall-en; do
  l=${id#*-}; [ "${id%-*}" = Wide ] && s=16x9 || s=9x16
  npx remotion render src/index.ts "$id" "out/$id.mp4" --muted --crf=17 --concurrency=3 --log=error || exit 1
  npx remotion ffmpeg -loglevel error -y -i "out/$id.mp4" -i sound.wav -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k -shortest -movflags +faststart "out/zo7al-code-$s-$l.mp4" && rm "out/$id.mp4" && echo "$id $SECONDS"
done
