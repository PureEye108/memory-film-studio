# Third-party notices

The code of Memory Film Studio is under the MIT licence (see `LICENSE`). It uses the work of others:

| What | Used for | Licence |
|---|---|---|
| [Natural Earth](https://www.naturalearthdata.com) | country, lake, river and province lines | public domain |
| [world-atlas](https://github.com/topojson/world-atlas) | packaged country outlines | ISC, copyright Michael Bostock |
| [GeoNames](https://www.geonames.org) | place names and positions (changed: shortened, some Vietnamese names corrected and added) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| [Be Vietnam Pro](https://github.com/bettergui/BeVietnamPro), [Dancing Script](https://github.com/googlefonts/DancingScript), [Playfair Display](https://github.com/clauseggers/Playfair) | fonts | SIL Open Font License 1.1, texts in `licenses/` |
| Sample photos in the small moving pictures, the manual and the videos: Vadim Sherbakov, Victoria Alexander, Jon Toney, davide ragusa, Linh Nguyen, Tom Butler, Florian Klauer, Laura Liberal, Aleksandar Vacić, Ben Moore, Aleksandra Boguslawska, Nathalie Gouzée, Alex Talmon, Go Wild, Afroz Nawaf, Lou Levit, Emanuele Pinna, Paul Evans, Vee O, Margaret Barley, Martin Wessely, Paweł Wojciechowski, Fré Sonneveld, Paul Jarvis, Angelina Odemchuk (Unsplash) | examples only | [Unsplash licence](https://unsplash.com/license) |
| [FFmpeg](https://ffmpeg.org) | reading and writing video; a separate program in the download, not part of this source | GPL v3, text in `licenses/` |
| [egui](https://github.com/emilk/egui) and the other Rust crates in `Cargo.lock` | window, images, sound analysis | mostly MIT or Apache-2.0, see each crate |

The artwork of the film styles (`assets/st`, drawn by `make/art.py`) and the music (`music`, made by `make/songs.py`) were made for this app. The music is [CC0](https://creativecommons.org/publicdomain/zero/1.0/): use it anywhere, no credit needed.

## FFmpeg in the downloads

FFmpeg is a separate program inside each download, unchanged from these builds:

- Windows and Linux: the "gpl" builds of [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)
- macOS: the builds of [ffmpeg.martin-riedl.de](https://ffmpeg.martin-riedl.de) (on macOS the program's signature is replaced)

The exact version is written in `FFmpeg-version.txt` beside the licences in each download. The source is
[FFmpeg](https://github.com/FFmpeg/FFmpeg) at that version; build scripts and library sources are listed on the two pages above.
You may replace it with any other FFmpeg build.
