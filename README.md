<p align="center"><img src="logo.svg" width="128" alt="yt2mp3 logo"></p>

# yt2mp3

![coverage](https://img.shields.io/badge/coverage-100%25-brightgreen)

Turn a YouTube link into an mp3 in the current directory. One self-contained binary:
[yt-dlp](https://github.com/yt-dlp/yt-dlp) and [ffmpeg](https://ffmpeg.org) are embedded
and unpacked to `~/Library/Caches/yt2mp3` on first run, so nothing else needs installing.

## Usage

    yt2mp3 <youtube-url>

Writes `<video title>.mp3` (best VBR quality) next to where you ran it. Playlist links download
only the single video. Exit code is `yt-dlp`'s, or `2` if no URL is given.

## Install

    cargo install --path .

`build.rs` downloads the pinned yt-dlp and ffmpeg into `vendor/` and verifies their SHA-256
checksums, refusing to build on a mismatch. The first build needs network and `curl`.

macOS arm64 only. Other targets fail the build with a clear message.

## Test

    cargo test

Unit tests are offline. Integration tests (`tests/real.rs`) run the real binary and download
real videos, including ones from @jaredforthmusic, so they need network access. Coverage:
`scripts/coverage.sh` runs everything under `cargo llvm-cov` and refreshes the badge above.

## Updating yt-dlp

YouTube changes break old yt-dlp versions every few weeks. Bump `YTDLP_URL` and `YTDLP_SHA`
in `build.rs` (checksum from the release's `SHA2-256SUMS`) and rebuild.

## License

GPL-3.0-or-later (see `LICENSE`). Embeds a GPL ffmpeg build; yt-dlp is Unlicense.
