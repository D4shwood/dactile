#!/bin/sh
# Makes every PNG of the app's icons from their SVG sources; run it
# after changing one. 16, 24 and 32 px have a drawing of their own, its
# lines on the pixels. Needs rsvg-convert and ImageMagick.
set -eu
cd "$(dirname "$0")/.."

render() { # source, size, target
  # With an alpha channel, which Tauri asks for, though nothing shows through.
  rsvg-convert -w "$2" -h "$2" "$1" | magick - -strip "PNG32:$3"
}

app=app/src-tauri/icons

for size in 16 24 32; do
  render "$app/logo-small.svg" "$size" "$app/${size}x$size.png"
done
for size in 48 64 128 256; do
  render "$app/logo.svg" "$size" "$app/${size}x$size.png"
done
render "$app/logo.svg" 512 "$app/icon.png"
magick "$app/16x16.png" "$app/24x24.png" "$app/32x32.png" "$app/48x48.png" \
  "$app/64x64.png" "$app/128x128.png" "$app/256x256.png" "$app/icon.ico"

# The browser's: its tab, and a phone's home screen.
web=app/public
cp "$app/logo-small.svg" "$web/icon.svg"
render "$app/logo.svg" 64 "$web/icon.png"
render "$app/logo.svg" 180 "$web/apple-touch-icon.png"

# The Microsoft Store's package (packaging/windows/store/).
store=packaging/windows/store
render "$app/logo.svg" 50 "$store/StoreLogo.png"
render "$app/logo.svg" 44 "$store/Square44.png"
render "$app/logo.svg" 150 "$store/Square150.png"
