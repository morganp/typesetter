#!/bin/sh
# Renders examples/demo.md in four looks using only command line options.
# Run from the repository root: sh examples/styles/render.sh
set -e
IN=examples/demo.md
OUT=examples/styles

typesetter render $IN -o $OUT/1-default.pdf

typesetter render $IN -o $OUT/2-sans-orange.pdf \
  --font "Noto Sans" --font-size 10 --accent '#b5541c' --numbered --toc \
  --header "{title} | {author}" --footer "{page}"

typesetter render $IN -o $OUT/3-academic.pdf \
  --template plain --font "New Computer Modern" --font-size 11 --margin 30mm \
  --numbered --footer "{page}"

typesetter render $IN -o $OUT/4-compact-landscape.pdf \
  --page letter --landscape --font "Noto Sans" --font-size 9 --margin 12mm \
  --accent '#5b3fa8' --header "" --footer "{title} | {page}/{pages}"
