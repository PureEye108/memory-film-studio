#!/usr/bin/env bash
# Runs the packed app like a user would: reads made-up photos and clips, makes a film, opens the window.
set -euo pipefail
name=$1; cd "$(dirname "$0")/.."; root=$PWD; mkdir -p shots t
case $name in
  windows-*) app="$root/work/Memory Film Studio/Memory Film Studio.exe"; ff="$root/work/Memory Film Studio/tools/ffmpeg.exe" ;;
  macos-*)   app="$root/work/dmg/Memory Film Studio.app/Contents/MacOS/memory-film-studio"; ff="$(dirname "$app")/ffmpeg" ;;
  linux-*)   app="$root/work/memory-film-studio/memory-film-studio"; ff="$root/work/memory-film-studio/tools/ffmpeg" ;;
esac
export JOURNEY_MAP_DATA="$root/t/data"; case $name in windows-*) JOURNEY_MAP_DATA=$(cygpath -w "$JOURNEY_MAP_DATA");; esac
cd t; mkdir -p "2026-05-01 Paris" "2026-05-04 Rome"; n=0
for d in "2026-05-01 Paris" "2026-05-04 Rome"; do for i in 1 2 3; do n=$((n+1)); day=${d%% *}; "$ff" -v error -y -f lavfi -i "gradients=s=1600x1200:seed=$n:n=5:r=1" -frames:v 1 "$d/IMG_${day//-/}_1${i}0000.jpg"; done; done
"$ff" -v error -y -f lavfi -i "testsrc2=s=1280x720:r=30:d=9" -f lavfi -i "sine=f=440:d=9" -c:v libx264 -pix_fmt yuv420p -c:a aac "2026-05-04 Rome/VID_20260504_150000.mp4"
"$ff" -v error -y -f lavfi -i "aevalsrc='0.4*sin(2*PI*220*t)*exp(-6*mod(t,0.6))':d=40" song.mp3
if [[ $name == macos-* ]]; then sips -s format heic "2026-05-01 Paris/IMG_20260501_110000.jpg" --out "2026-05-01 Paris/IMG_20260501_140000.heic" > /dev/null; fi
"$app" --auto "2026-05-01 Paris" "2026-05-04 Rome" --music song.mp3 --clip-sound --pace 2 --height 720 --out film.mp4 > log.txt 2> err.txt || { cat log.txt err.txt; exit 1; }
cat log.txt; grep -q " 0 not readable" log.txt; grep -q Rome log.txt
"$ff" -hide_banner -i film.mp4 2> info.txt || true; grep -E "Duration|Video:|Audio:" info.txt; grep -q "1280x720" info.txt; grep -q "Audio:" info.txt
"$ff" -v error -y -i film.mp4 -vf "fps=1/4,scale=320:-1,tile=6x5" -frames:v 1 "$root/shots/$name-film.jpg"
"$ff" -hide_banner -filters 2>/dev/null | grep -c vidstab || echo "note: no clip steadying in this FFmpeg"
# every film style draws, with the music that comes with the app
mkdir -p st; for s in map garland lanterns book sketch train tree stars slides gallery; do mkdir -p st/$s; "$app" --auto "2026-05-01 Paris" "2026-05-04 Rome" --style $s --height 360 --stills 9,20,31 --dir st/$s > st/$s.txt 2>&1 || { cat st/$s.txt; exit 1; }; [[ $(ls st/$s | wc -l) == 3 ]]; echo "style $s ok"; done
i=0; for f in $(ls st/*/*.jpg); do cp $f st/$(printf %03d $i).jpg; i=$((i+1)); done; "$ff" -v error -y -framerate 1 -i st/%03d.jpg -vf "scale=384:-1,tile=3x10" -frames:v 1 "$root/shots/$name-styles.jpg"
"$app" --auto "2026-05-01 Paris" "2026-05-04 Rome" --style slides --music 11 --pace 2 --height 360 --out film2.mp4 > log2.txt 2> err2.txt || { cat log2.txt err2.txt; exit 1; }
"$ff" -hide_banner -i film2.mp4 2> info2.txt || true; grep -q "Audio:" info2.txt; echo "music from the app ok"
# a short piece in 4K and in 8K, with the processor or whatever writes video on this machine
for k in "2160 3840x2160 24" "4320 7680x4320 5"; do set -- $k; FILM_FRAMES=$3 "$app" --auto "2026-05-01 Paris" "2026-05-04 Rome" --style garland --music 1 --height $1 --out big$1.mp4 > big.txt 2> bige.txt || { cat big.txt bige.txt; exit 1; }; tail -1 big.txt; "$ff" -hide_banner -i big$1.mp4 2> info3.txt || true; grep "Video:" info3.txt; grep -q $2 info3.txt; "$ff" -v error -i big$1.mp4 -f null -; done
# the window: the app writes "window ready" after it has really drawn five pictures
export JOURNEY_MAP_TEST=1; lg="$root/t/data/log.txt"; rm -f "$lg"
ready() { cat "$lg" 2>/dev/null || true; grep -q "window ready" "$lg" || { echo "THE WINDOW DID NOT OPEN"; exit 1; }; echo "window ok"; }
run=("$app"); if [[ $name == linux-* ]]; then run=(xvfb-run -a -s "-screen 0 1400x860x24" bash -c '"$0" & p=$!; sleep 14; import -window root "'"$root/shots/$name-window.png"'"; kill -0 $p; r=$?; kill $p; exit $r' "$app"); "${run[@]}"; ready; exit 0; fi
"${run[@]}" & p=$!; sleep 18
if [[ $name == macos-* ]]; then screencapture -x "$root/shots/$name-window.png" || true; kill -0 $p; kill $p; else powershell -NoProfile -Command "Add-Type -A System.Windows.Forms,System.Drawing; \$b=[Windows.Forms.Screen]::PrimaryScreen.Bounds; \$i=New-Object Drawing.Bitmap \$b.Width,\$b.Height; \$g=[Drawing.Graphics]::FromImage(\$i); \$g.CopyFromScreen(0,0,0,0,\$i.Size); \$i.Save('$(cygpath -w "$root/shots/$name-window.png")')" || true; tasklist | grep -i "Memory Film Studio" ; taskkill //F //IM "Memory Film Studio.exe" || true; fi
ready
