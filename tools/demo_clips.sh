#!/usr/bin/env sh
# Rebuilds the README demo clips (assets/demo_typing.webp, _mouse, _pet, _pickup, _music and _nap)
# as 60 fps animated WebP. Needs ffmpeg with libwebp on the PATH.
# Run from the repository root: sh tools/demo_clips.sh
set -eu
cargo run -q --release -p deskfur-core --example demo_clips
for name in typing mouse pet pickup music nap; do
  ffmpeg -v error -y -framerate 60 -i "out/demo/$name/f%04d.png" \
    -c:v libwebp_anim -quality 75 -compression_level 6 -loop 0 "assets/demo_$name.webp"
  echo "assets/demo_$name.webp: $(wc -c < "assets/demo_$name.webp") bytes"
done
