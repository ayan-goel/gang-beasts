#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p ../../assets/maps/relay
blender -b -t 4 --python-exit-code 1 -P relay/build.py -- .cache --bake
node relay/compress.mjs
for map in enamel sunset occlusion; do
  toktx --t2 --encode uastc --uastc_quality 2 --zcmp 15 --genmipmap --assign_oetf srgb "../../assets/maps/relay/$map.ktx2" ".cache/$map.png"
done
