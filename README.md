# Journey Map Video

**Turn your photos and videos into a calm journey film: a paper map on a wooden table, photos laid down one by one, travel by van or paper plane.**

A free app for **Windows, macOS and Linux**, in English, Tiếng Việt, Français, Español and Deutsch. It works offline, without AI, without an account. Your photos are only read, never changed, and never leave your computer.

![A van drives along the paper map from Brussels to Paris](docs/journey.jpg)

## Download

**[Get the latest version](https://github.com/PureEye108/journey-map-video/releases/latest)** and pick the file for your computer:

| Your computer | File | Start it |
|---|---|---|
| Windows 10 or 11 | `…-windows-x64.zip` | unpack, double-click `Journey Map Video.exe` |
| Windows on ARM (Snapdragon) | `…-windows-arm64.zip` | the same |
| Mac with Apple chip (M1 or newer) | `…-macos-apple.dmg` | open, drag the app to Applications |
| Mac with Intel chip | `…-macos-intel.dmg` | the same |
| Linux, most PCs | `…-linux-x64.AppImage` or `.tar.gz` | allow it to run, then double-click |
| Linux on ARM | `…-linux-arm64.AppImage` or `.tar.gz` | the same |

macOS 12 or newer. Linux with glibc 2.35 or newer (Ubuntu 22.04, Fedora 36, Debian 12 and later).

**The app is not signed**, because signing costs money every year. The first time:

- **Windows:** "Windows protected your PC" → *More info* → *Run anyway*.
- **Mac:** open the app once, close the warning, then go to *System Settings → Privacy & Security* and press *Open Anyway*.

There is no version for phones and tablets.

## Five steps

1. **Photos**: drop in folders or files (JPG, iPhone HEIC, camera RAW, videos).
2. **Sort**: the app makes events by date and place, month by month, and picks sharp, different photos for each. Fix anything by hand: join, split, move, rename, change the date or place. There is undo.
3. **Map**: automatic, a region (Vietnam, Europe, Asia, the whole world…), any country, or move and zoom it yourself.
4. **Text and music**: opening letter, title, closing cards, a song, and the speed. Photos can arrive on the beat.
5. **Make video**: look at the preview, then make a Full HD MP4.

![The map step of the app, showing western Europe](docs/app.png)

![An opening card: Our Spring in Europe, 2026](docs/title.jpg)

## How it finds date and place

- **Date:** camera information, then the file or folder name (`IMG_20260805…`, `2026-08-05 Hoi An`), then the file's own date, marked as not certain.
- **Place:** GPS, then a town in the folder name, then a photo with GPS taken within 4 hours. Guesses are marked "(guess)".
- Photos sent through chat apps lose both. Put them in a folder named like `2026-08-05 Hoi An`.

More in [GUIDE.txt](GUIDE.txt).

## Good to know

- The app is new. Each version is built and tried automatically on all six systems, but it has been used on few real computers. Please [report problems](https://github.com/PureEye108/journey-map-video/issues) and add `log.txt` (*Project → Show the app's data folder*). Remove file names you don't want to show.
- Change the language at the top right.
- Steadying of shaky clips works on Windows and Linux, not yet on Mac.
- The first reading of a big folder is slow. After that it is remembered.
- Pictures are drawn by the processor, so a fast PC makes the video sooner. The video encoder of a NVIDIA, Intel, AMD or Apple chip is used when it is available.
- The app goes online only when you press a map pack download.

## Build it yourself

```
cargo build --release
```

Put `ffmpeg` in a `tools` folder beside the program, or have it on the PATH. Tests: `cargo test --release`. The downloads are made by `scripts/package.sh`, see `.github/workflows/build.yml`.

**Add a language:** add a column to `assets/lang.txt` and a line in `src/lang.rs`. A test checks that nothing is missing.

Without the window:

```
journey-map-video --auto "D:\Photos\2026" --area Vietnam --music song.mp3 --out film.mp4
```

## Tiếng Việt

Ứng dụng miễn phí cho Windows, macOS và Linux, có tiếng Việt, chạy không cần mạng, không dùng AI: chọn ảnh và video, ứng dụng tự xếp theo ngày và nơi chụp, bạn sửa lại bằng tay nếu cần, chọn bản đồ (Việt Nam, châu Âu hay bất kỳ nước nào), thêm lời và nhạc, rồi tạo video hành trình. Bản đồ có Quần đảo Hoàng Sa và Quần đảo Trường Sa.

[Tải bản mới nhất](https://github.com/PureEye108/journey-map-video/releases/latest), chọn tệp cho máy của bạn: Windows (`windows-x64.zip`), Mac chip Apple (`macos-apple.dmg`), Mac chip Intel (`macos-intel.dmg`) hoặc Linux. Chọn ngôn ngữ ở góc trên bên phải.

Lần đầu mở, máy có thể cảnh báo vì ứng dụng chưa được ký. Trên Windows: *More info → Run anyway*. Trên Mac: *System Settings → Privacy & Security → Open Anyway*.

Liên hệ: [pureeye.art](https://pureeye.art/#contact)

## Contact

[pureeye.art](https://pureeye.art/#contact) · [report a problem or suggest an idea](https://github.com/PureEye108/journey-map-video/issues)

## Licence

Code: [MIT](LICENSE). Maps, place names, fonts and FFmpeg: see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
