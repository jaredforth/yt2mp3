# yt2mp3

Download a YouTube link as mp3 into the current directory. Single self-contained binary:
yt-dlp and ffmpeg are embedded and unpacked to `~/Library/Caches/yt2mp3` on first run.

    cargo install --path .     # build.rs downloads + checksum-verifies the tools (macOS arm64 only)
    yt2mp3 <youtube-url>

Licensed GPL-3.0-or-later (embeds a GPL ffmpeg build; yt-dlp is Unlicense).
