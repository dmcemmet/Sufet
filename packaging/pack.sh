#!/bin/sh
# Packs a finished build for the system it runs on. Usage, from the project:
#   sh packaging/pack.sh linux|macos|windows path/to/sufet
# The archive is left in dist/.
set -eu
system=$1
program=$2
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
name=sufet-$version-$system
rm -rf "dist/$name"
mkdir -p "dist/$name"
cp LICENSE "dist/$name/LICENSE.txt"
cp packaging/read_me_first.txt "dist/$name/"
# The typefaces have a licence of their own.
mkdir "dist/$name/fonts-licence"
cp assets/fonts/*.txt "dist/$name/fonts-licence/"
case $system in
linux)
    cp "$program" packaging/sufet.desktop "dist/$name/"
    cp assets/icon/512.png "dist/$name/sufet.png"
    # The way into the library of a Steam Deck.
    cp packaging/steamos/install_on_steamos.sh "dist/$name/"
    mkdir -p "dist/$name/steamos/art"
    cp packaging/steamos/install.py "dist/$name/steamos/"
    cp assets/steam/* "dist/$name/steamos/art/"
    tar -C dist -czf "dist/$name.tar.gz" "$name"
    ;;
macos)
    app="dist/$name/Sufet.app/Contents"
    mkdir -p "$app/MacOS" "$app/Resources"
    cp "$program" "$app/MacOS/sufet"
    cp assets/icon/sufet.icns "$app/Resources/"
    # Built with `apart`, the program reads these instead of holding them.
    mkdir -p "$app/Resources/assets/atlas" "$app/Resources/assets/audio"
    cp assets/atlas/*.webp "$app/Resources/assets/atlas/"
    cp assets/audio/*.ogg "$app/Resources/assets/audio/"
    sed "s/VERSION/$version/" packaging/Info.plist > "$app/Info.plist"
    # Without any signature an Apple processor would not run it at all.
    codesign --force --sign - "dist/$name/Sufet.app"
    ditto -c -k --keepParent "dist/$name" "dist/$name.zip"
    ;;
windows)
    cp "$program" "dist/$name/"
    (cd dist && 7z a -bso0 "$name.zip" "$name")
    ;;
*)
    echo "unknown system: $system" >&2
    exit 1
    ;;
esac
rm -rf "dist/$name"
ls -l dist
