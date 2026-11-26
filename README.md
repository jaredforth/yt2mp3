<p align="center"><img src="logo.svg" width="128" alt="yt2mp3 logo"></p>

# yt2mp3

![coverage](https://img.shields.io/badge/coverage-100%25-brightgreen)

Turn a YouTube link into an mp3 in the current directory. A ~1.4 MB binary. On first run it downloads a pinned, checksum-verified
[yt-dlp](https://github.com/yt-dlp/yt-dlp) to `~/Library/Caches/yt2mp3` (needs network, `curl` and `shasum`, both
ship with macOS). Audio is decoded with symphonia and encoded with LAME in-process, so no ffmpeg.

## Usage

    yt2mp3 <youtube-url>

Writes `<video title>.mp3` (best VBR quality) next to where you ran it. A playlist link downloads
every video into a `<playlist title>/` directory (unavailable videos are skipped). Exit code is
`yt-dlp`'s (or `1` if a transcode fails), or `2` if no URL is given.

## Install

    cargo install --path .

macOS only (the pinned yt-dlp is the macOS build).

## Test

    cargo test

Unit tests are offline. Integration tests (`tests/real.rs`) run the real binary and download
real videos, including ones from @jaredforthmusic, so they need network access. Coverage:
`scripts/coverage.sh` runs everything under `cargo llvm-cov` and refreshes the badge above.

## Updating yt-dlp

YouTube changes break old yt-dlp versions every few weeks. Bump `YTDLP_URL` and `YTDLP_SHA`
in `src/lib.rs` (checksum from the release's `SHA2-256SUMS`) and rebuild.

## License

GPL-3.0-or-later (see `LICENSE`). Links LAME (LGPL) and symphonia (MPL-2.0); downloads yt-dlp (Unlicense) at runtime.
