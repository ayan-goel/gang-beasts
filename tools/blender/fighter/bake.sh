#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
blender -b -t 4 --python-exit-code 1 -P fighter/build.py -- .cache
node fighter/compress.mjs
for name in sprout sprout-light; do
  toktx --t2 --encode uastc --uastc_quality 2 --zcmp 15 --genmipmap --assign_oetf linear "../../assets/fighters/$name.ktx2" ".cache/$name.png"
done
blender -b --python-exit-code 1 -P fighter/wardrobe.py -- .cache
node relay/compress.mjs --wardrobe
