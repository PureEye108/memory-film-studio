#!/usr/bin/env bash
# Builds the download for one system. Usage: package.sh <name> <cargo target>
#   names: windows-x64 windows-arm64 macos-apple macos-intel linux-x64 linux-arm64
set -euo pipefail
name=$1; target=$2; cd "$(dirname "$0")/.."
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); bin=target/$target/release/memory-film-studio; out=$PWD/dist; rm -rf work; mkdir -p work "$out"
get() { curl -fL --retry 4 --retry-delay 3 -sS -o "$2" "$1"; }
btbn=https://github.com/BtbN/FFmpeg-Builds/releases/download/latest
case $name in
  windows-x64)   get $btbn/ffmpeg-master-latest-win64-gpl.zip work/f.zip;    (cd work && 7z x -y f.zip > /dev/null); ff=$(ls work/*/bin/ffmpeg.exe) ;;
  windows-arm64) get $btbn/ffmpeg-master-latest-winarm64-gpl.zip work/f.zip; (cd work && 7z x -y f.zip > /dev/null); ff=$(ls work/*/bin/ffmpeg.exe) ;;
  linux-x64)     get $btbn/ffmpeg-master-latest-linux64-gpl.tar.xz work/f.txz;    tar xJf work/f.txz -C work; ff=$(ls work/*/bin/ffmpeg) ;;
  linux-arm64)   get $btbn/ffmpeg-master-latest-linuxarm64-gpl.tar.xz work/f.txz; tar xJf work/f.txz -C work; ff=$(ls work/*/bin/ffmpeg) ;;
  macos-apple)   get https://ffmpeg.martin-riedl.de/redirect/latest/macos/arm64/release/ffmpeg.zip work/f.zip; (cd work && unzip -q f.zip); ff=work/ffmpeg ;;
  macos-intel)   get https://ffmpeg.martin-riedl.de/redirect/latest/macos/amd64/release/ffmpeg.zip work/f.zip; (cd work && unzip -q f.zip); ff=work/ffmpeg ;;
esac
chmod +x "$ff"; src=BtbN/FFmpeg-Builds; case $name in macos-*) src=https://ffmpeg.martin-riedl.de ;; *) src=https://github.com/BtbN/FFmpeg-Builds ;; esac
extras() { # licences and guide
  mkdir -p "$1"; cp licenses/* "$1/"; cp LICENSE "$1/MemoryFilmStudio-MIT.txt"; cp THIRD-PARTY-NOTICES.md "$1/"
  { echo "FFmpeg in this download (unchanged build from $src):"; "$ff" -version | tr -d '\r'; echo; echo "Source of FFmpeg: https://github.com/FFmpeg/FFmpeg (the version above) or https://ffmpeg.org/download.html"; echo "Build scripts and library sources: $src"; } > "$1/FFmpeg-version.txt"
}
case $name in
  windows-*)
    d="work/Memory Film Studio"; mkdir -p "$d/tools" "$d/packs"; cp $bin.exe "$d/Memory Film Studio.exe"; cp "$ff" "$d/tools/"; cp packs/provinces.jmg "$d/packs/"; cp -r music "$d/"; sed 's/$/\r/' GUIDE.txt > "$d/README.txt"; extras "$d/licenses"
    (cd work && 7z a -tzip -mx=7 "$out/MemoryFilmStudio-$ver-$name.zip" "Memory Film Studio" > /dev/null) ;;
  linux-*)
    d="work/memory-film-studio"; mkdir -p "$d/tools" "$d/packs"; cp $bin "$d/"; cp "$ff" "$d/tools/"; cp packs/provinces.jmg "$d/packs/"; cp -r music "$d/"; cp GUIDE.txt "$d/README.txt"; cp assets/icon.png "$d/"; extras "$d/licenses"
    tar czf "$out/MemoryFilmStudio-$ver-$name.tar.gz" -C work memory-film-studio
    a=work/AppDir; mkdir -p $a/usr/bin/tools $a/usr/share/memory-film-studio/packs $a/usr/share/icons/hicolor/256x256/apps; cp $bin $a/usr/bin/; cp "$ff" $a/usr/bin/tools/; cp packs/provinces.jmg $a/usr/share/memory-film-studio/packs/; cp -r music $a/usr/share/memory-film-studio/; extras $a/usr/share/doc/memory-film-studio
    cp assets/icon.png $a/memory-film-studio.png; cp assets/icon.png $a/usr/share/icons/hicolor/256x256/apps/memory-film-studio.png; ln -s usr/bin/memory-film-studio $a/AppRun
    printf '[Desktop Entry]\nType=Application\nName=Memory Film Studio\nComment=Turns photos and videos into calm films\nComment[vi]=Làm phim kỷ niệm từ ảnh và video\nExec=memory-film-studio %%f\nIcon=memory-film-studio\nCategories=AudioVideo;Graphics;\nTerminal=false\n' > $a/memory-film-studio.desktop
    m=$(uname -m); get https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$m.AppImage work/ait; chmod +x work/ait; ARCH=$m work/ait --appimage-extract-and-run $a "$out/MemoryFilmStudio-$ver-$name.AppImage" > /dev/null ;;
  macos-*)
    a="work/dmg/Memory Film Studio.app/Contents"; mkdir -p "$a/MacOS" "$a/Resources/packs"; cp $bin "$a/MacOS/"; cp "$ff" "$a/MacOS/ffmpeg"; cp packs/provinces.jmg "$a/Resources/packs/"; cp -r music "$a/Resources/"; extras "$a/Resources/licenses"
    i=work/icon.iconset; mkdir $i; for s in 16 32 128 256 512; do sips -z $s $s assets/icon-1024.png --out $i/icon_${s}x$s.png > /dev/null; sips -z $((s*2)) $((s*2)) assets/icon-1024.png --out $i/icon_${s}x$s@2x.png > /dev/null; done; iconutil -c icns $i -o "$a/Resources/icon.icns"
    cat > "$a/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Memory Film Studio</string><key>CFBundleDisplayName</key><string>Memory Film Studio</string>
<key>CFBundleIdentifier</key><string>io.github.pureeye108.memoryfilmstudio</string><key>CFBundleExecutable</key><string>memory-film-studio</string>
<key>CFBundleIconFile</key><string>icon</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>$ver</string><key>CFBundleVersion</key><string>$ver</string>
<key>LSMinimumSystemVersion</key><string>12.0</string><key>NSHighResolutionCapable</key><true/><key>LSApplicationCategoryType</key><string>public.app-category.video</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>vi</string><string>fr</string><string>es</string><string>de</string></array>
</dict></plist>
P
    # no Apple certificate: signed only for this computer's own check ("ad hoc")
    codesign --force -s - "$a/MacOS/ffmpeg"; codesign --force -s - "work/dmg/Memory Film Studio.app"; codesign --verify --strict "work/dmg/Memory Film Studio.app"
    cp GUIDE.txt work/dmg/README.txt; ln -s /Applications work/dmg/Applications
    for t in 1 2 3 4; do hdiutil create -quiet -volname "Memory Film Studio" -srcfolder work/dmg -ov -format UDZO "$out/MemoryFilmStudio-$ver-$name.dmg" && break; sleep 5; done ;;
esac
ls -la "$out"
