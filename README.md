# Journey Map Video

**Turn your photos and videos into a calm journey film: a paper map on a wooden table, photos laid down one by one, travel by van or paper plane.**

A free Windows app. It works offline, without AI, without an account. Your photos are only read, never changed, and never leave your PC.

![A van drives along the paper map from Brussels to Paris](docs/journey.jpg)

## Download

**[Get the latest version](https://github.com/PureEye108/journey-map-video/releases/latest)**: download the zip, unpack it, and double-click `Journey Map Video.exe`. Windows 10 or 11, 64-bit.

The app is not signed, so Windows may show "Windows protected your PC" the first time: choose *More info*, then *Run anyway*.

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

- Version 1.0 is new and has been tested on few computers. Please report problems under *Issues*, with `data\log.txt` from the app's folder. Remove file names you don't want to show.
- The first reading of a big folder is slow. After that it is remembered.
- Pictures are drawn by the processor, so a fast PC makes the video sooner. NVIDIA, Intel or AMD video encoding is used when it is available.
- The app goes online only when you press a map pack download.

## Build it yourself

```
cargo build --release
```

Put `ffmpeg.exe` in a `tools` folder beside the program, or have it on the PATH. From Linux, use the target `x86_64-pc-windows-gnu`. Tests: `cargo test --release`.

Without the window:

```
journey-map-video --auto "D:\Photos\2026" --area Vietnam --music song.mp3 --out film.mp4
```

## Tiếng Việt

Ứng dụng Windows miễn phí, chạy không cần mạng, không dùng AI: chọn ảnh và video, ứng dụng tự xếp theo ngày và nơi chụp, bạn sửa lại bằng tay nếu cần, chọn bản đồ (Việt Nam, châu Âu hay bất kỳ nước nào), thêm lời và nhạc, rồi tạo video hành trình. Bản đồ có Quần đảo Hoàng Sa và Quần đảo Trường Sa.

[Tải bản mới nhất](https://github.com/PureEye108/journey-map-video/releases/latest), giải nén rồi mở `Journey Map Video.exe`.

## Licence

Code: [MIT](LICENSE). Maps, place names, fonts and FFmpeg: see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
