#!/bin/sh
# Génère les icônes de l'app à partir de icon.png (à lancer sur macOS : utilise sips et iconutil).
#   app/assets/icon.png   512 px, intégrée au binaire (icône de fenêtre / Dock, toutes plateformes)
#   app/assets/jovian.icns  icône du bundle macOS (Jovian.app)
#   app/assets/jovian.ico   icône de l'exécutable Windows
set -e
cd "$(dirname "$0")/.."
SRC=icon.png
OUT=app/assets
mkdir -p "$OUT"

sips -z 512 512 "$SRC" --out "$OUT/icon.png" >/dev/null

ICONSET=$(mktemp -d)/jovian.iconset
mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z $s $s "$SRC" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d "$SRC" --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$OUT/jovian.icns"
rm -rf "$(dirname "$ICONSET")"

sips -s format ico -z 256 256 "$SRC" --out "$OUT/jovian.ico" >/dev/null
echo "Icônes générées dans $OUT"
