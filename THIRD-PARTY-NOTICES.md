# Third-party notices

The code of Journey Map Video is under the MIT licence (see `LICENSE`). It uses the work of others:

| What | Used for | Licence |
|---|---|---|
| [Natural Earth](https://www.naturalearthdata.com) | country, lake, river and province lines | public domain |
| [world-atlas](https://github.com/topojson/world-atlas) | packaged country outlines | ISC, copyright Michael Bostock |
| [GeoNames](https://www.geonames.org) | place names and positions (changed: shortened, some Vietnamese names corrected and added) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| [Be Vietnam Pro](https://github.com/bettergui/BeVietnamPro), [Dancing Script](https://github.com/googlefonts/DancingScript), [Playfair Display](https://github.com/clauseggers/Playfair) | fonts | SIL Open Font License 1.1, texts in `licenses/` |
| [FFmpeg](https://ffmpeg.org) | reading and writing video; a separate program in the download, not part of this source | GPL v3, text in `licenses/` |
| [egui](https://github.com/emilk/egui) and the other Rust crates in `Cargo.lock` | window, images, sound analysis | mostly MIT or Apache-2.0, see each crate |

## FFmpeg in the download

`tools\ffmpeg.exe` is the unchanged "win64-gpl" build from
[BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds), version `N-130592-g2f9b44c128-20261223`.
Its source is FFmpeg at commit [`2f9b44c128`](https://github.com/FFmpeg/FFmpeg/commit/2f9b44c128);
the build scripts and the sources of the libraries inside it are listed in the BtbN repository.
You may replace it with any other FFmpeg build.
