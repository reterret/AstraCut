# AstraCut

A free, offline video editor written in Rust. Edit on a four-track timeline, preview the result, and export H.264 MP4 with stereo AAC. No watermark, account, subscription, or external codec installation.

[Download for Windows x64](https://github.com/reterret/AstraCut/releases/latest) · [The Unlicense](LICENSE)

![AstraCut editing the included Pacific Drift demo](assets/editor.png)

## First edit

1. Extract the Windows release ZIP and run **AstraCut.exe**. The editable *Pacific Drift* project opens on launch. Press **Space** to preview it or choose **Menu → New project** to start fresh.
2. Drop files into the window or press **Ctrl+I**. The first import goes onto an empty timeline automatically. Click a thumbnail to append a shot, or drag it to a specific time. Drop onto the upper overlay track for picture-in-picture.
3. Drag a clip to move it or drag its edges to trim it. Click the ruler to seek, select a clip, then press **Ctrl+B** to split it. The magnet toggles snapping. The mouse wheel pans the timeline.
4. Drag the selected layer in the monitor to position it. Use the inspector for scale, rotation, color, opacity, speed, fades and volume. Click the aspect ratio to cycle through landscape, portrait and square.
5. Add titles from **Text** or import UTF-8 SubRip files under **Text → Captions**. Select the orange clip to edit the wording, timing, color or backdrop. Text is burned into exported frames.
6. Save with **Ctrl+S**. An `.astra` file stores the edit and references the original media by path. Keep those files in place. **Menu → Recover autosave** opens the most recent local recovery snapshot.
7. Press **Ctrl+E** to choose export settings and a destination. The output replaces the destination only after rendering finishes.

![AstraCut export panel](assets/export.png)

## Media support

| Input | Supported in 0.1 |
| --- | --- |
| Video | Non-fragmented MP4, M4V and compatible MOV with H.264/AVC video and optional AAC-LC audio |
| Still images | PNG, JPEG, WebP, BMP |
| Audio | WAV, MP3, FLAC, Ogg Vorbis, M4A and AAC through Rodio and Symphonia |
| Captions | SRT and manually timed text |
| Output | H.264 MP4, optional 48 kHz stereo AAC, 24/25/30/60 fps, 360p to 1080p |

This first release targets short projects. Rendering is CPU-based and decoded audio is kept in memory. High-resolution files and long seeks can slow preview. The editor uses a 30 fps stepping grid. Changing clip speed also changes audio pitch. Overlapping clips on the same lane stack in project order. Image transparency is flattened, and the timeline repeats each source thumbnail. HEVC, HDR color management, speech recognition and automatic captions are outside this release.

## Build

Use stable Rust with the desktop build tools for your platform. Windows x64 is the tested target. The Windows build uses the MSVC toolchain, the Windows SDK and a graphics driver with OpenGL support.

```sh
cargo run --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
```

For a headless 360p check, run `cargo run --release --locked -- --render demo demo.mp4`. Replace `demo` with an `.astra` project or an input video path to render a different source.

## Implementation and license

The editor uses eframe/egui for the workspace, rust_h264 and rusty_h264-encoder for AVC, mp4 for the container, ruaac for AAC, and Rodio for audio playback. Preview and export share the same Rust compositor and mixer. No FFmpeg executable, native codec library or webview is required.

AstraCut's own code is released under [The Unlicense](LICENSE). Third-party libraries and fonts retain their licenses. Windows archives include third-party notices. The [demo stills](assets/README.md) are AI-generated and the wave ambience is synthesized locally.
