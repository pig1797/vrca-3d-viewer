# Third-Party Licenses

`vrca-3d-viewer` is statically linked against the following open-source Rust crates (all permissive MIT / Apache-2.0 / BSD / Zlib licenses compatible with AGPL-3.0-only):

| Crate | Purpose | License |
| --- | --- | --- |
| `base64` | Base64 encoding for WebView2 IPC payloads | MIT OR Apache-2.0 |
| `crc32fast` | Fast CRC32 computation | MIT OR Apache-2.0 |
| `lz4_flex` | Pure-Rust LZ4 block decompression for UnityFS | MIT |
| `png` | PNG encoder for texture thumbnails and exports | MIT OR Apache-2.0 |
| `rfd` | Native Windows file open/save dialogs | MIT |
| `serde` / `serde_json` | JSON serialization for IPC and CLI inspection | MIT OR Apache-2.0 |
| `sha2` | SHA-256 hashing | MIT OR Apache-2.0 |
| `tao` | Cross-platform native windowing | Apache-2.0 |
| `texture2ddecoder` | Unity Texture2D block compression decoder (BC/DXT/ETC/ASTC/Crunch) | MIT |
| `wry` | Native Edge WebView2 embedding | Apache-2.0 OR MIT |
| `xz2` | LZMA decompression for UnityFS bundles | MIT OR Apache-2.0 |
| `winres` | Windows EXE icon & version resource embedding (build-time) | MIT |
