<p align="center">
  <a href="./README.zh-CN.md"><img src="./assets/badges/lang-zh.svg" alt="简体中文" height="34"></a>&nbsp;
  <a href="./README.md"><img src="./assets/badges/lang-en-active.svg" alt="English" height="34"></a>&nbsp;
  <a href="./README.ja.md"><img src="./assets/badges/lang-ja.svg" alt="日本語" height="34"></a>&nbsp;
  <a href="./README.ko.md"><img src="./assets/badges/lang-ko.svg" alt="한국어" height="34"></a>
</p>

<p align="center">
  <a href="https://github.com/pig1797/vrca-3d-viewer/releases/latest/download/VRCA-3D-Viewer.exe"><img src="./assets/badges/download-exe-en.svg" alt="Download VRCA-3D-Viewer.exe" height="50"></a>
</p>

> [!TIP]
> - **中文**: 直接点上方蓝色按钮下载 **VRCA-3D-Viewer.exe** 双击即用（**不要**点右上角绿色 **Code → Download ZIP** 下载源码）· [查看中文说明](./README.zh-CN.md)
> - **EN**: Click the blue button above to download **VRCA-3D-Viewer.exe** directly (do **not** click green **Code → Download ZIP**).
> - **日本語**: 上の青いボタンから **VRCA-3D-Viewer.exe** を直接ダウンロードしてください（右上の **Code → Download ZIP** ではありません）· [日本語ドキュメント](./README.ja.md)
> - **한국어**: 위 파란색 버튼을 눌러 **VRCA-3D-Viewer.exe** 를 바로 다운로드하세요 (**Code → Download ZIP** 아님) · [한국어 문서](./README.ko.md)

# VRCA 3D Viewer

**Original Author: Mianchuan (眠川) · License: AGPL-3.0-only**

> [!NOTE]
> **Early Work-in-Progress**: This project is currently a just-for-fun experimental build — shader rendering, normal/transparency handling, and radial wheel FX playback still have rough edges and may differ from Unity. Future optimizations may come as time permits.

A **1.44 MB single-file, 100% offline, pure Rust + WebView2 + WebGL2** 3D model viewer, texture browser, and VRChat PC Performance Rank inspector for `.vrca` avatar asset bundles.

Open and inspect VRChat `.vrca` avatars in seconds — **no Unity Editor, no AssetStudio, no Electron, no Python, no internet connection required**.

## Key Features

- **Pure-Rust UnityFS & SerializedFile Parser**: Parses LZ4 / LZMA compressed `UnityFS` bundles, `SerializedFile` TypeTrees, `Mesh` (`m_VertexData` + `.resS` streaming), `SkinnedMeshRenderer` / `MeshRenderer`, `Transform` hierarchy, `Material`, and `Texture2D` natively in Rust.
- **100% Offline WebGL2 3D Viewport**: Zero CDN dependencies. Smooth orbit / pan / zoom / auto-frame camera, Textured / Clay / Wireframe render modes, floor grid toggle, auto-spin, and per-mesh visibility toggles & highlight.
- **VRChat PC Performance Inspector**: Real-time summary of Triangles, Vertices, Skinned & Static Meshes, Material Slots, Bones, BlendShapes, Texture VRAM estimate (MB), and VRChat PC Performance Rank (`Excellent` → `Very Poor`).
- **Texture Gallery & PNG Export**: Decodes DXT1 / DXT5 / BC7 / ETC / ASTC / Crunch / RGBA32 textures natively via `texture2ddecoder` with live thumbnails and 1-click full-resolution PNG export.
- **Built-in 4-Language UI**: Switch live between **中文 / English / 日本語 / 한국어** inside the app (auto-detects system language).
- **Single-File Portable Binary (~1.44 MB)**: Static CRT (`/MT`), zero external DLLs, drag-and-drop `.vrca` files directly onto the window.

## Quick Start (Windows x64)

1. Click the blue **Download .EXE** button at the top (or open [Releases](https://github.com/pig1797/vrca-3d-viewer/releases/latest)).
2. Double-click `VRCA-3D-Viewer.exe` (Windows 10/11 built-in Edge WebView2 runtime is used).
3. Drag and drop any `.vrca` file into the window — or click **Open .vrca**.

### CLI Inspection Mode

```powershell
# Self-test
.\VRCA-3D-Viewer.exe --self-test

# Headless JSON inspection of a .vrca file (read-only)
.\VRCA-3D-Viewer.exe --inspect "C:\path\to\avatar.vrca"
```

## Build from Source

Requires Rust toolchain (`stable-x86_64-pc-windows-msvc`).

```powershell
cargo build --release
# Output: target\release\vrca-3d-viewer.exe
```

## Related Projects (Mianchuan VRChat Pure-Rust Trio)

- [mianchuan-vrc-hotupload](https://github.com/pig1797/mianchuan-vrc-hotupload) — VRChat Avatar & World hot-swap uploader without Unity
- [vrca-local-analyzer](https://github.com/pig1797/vrca-local-analyzer) — Offline `.vrca` avatar password lock analyzer & solver
- [vrca-3d-viewer](https://github.com/pig1797/vrca-3d-viewer) — Offline `.vrca` 3D model viewer & texture/performance inspector *(this repo)*

## License & Attribution

- Licensed under [AGPL-3.0-only](./LICENSE).
- Third-party crates and licenses are listed in [THIRD-PARTY.md](./THIRD-PARTY.md).
- Any redistribution or derivative work must preserve the original author attribution (**Original Author: Mianchuan / 原作者：眠川**) and comply with AGPL-3.0.

<details>
<summary>🌐 Multilingual Overview · 多语言简介 / 日本語概要 / 한국어 요약</summary>

- **简体中文 / 繁體中文**：VRChat `.vrca` 模型 3D 离线预览工具（纯 Rust + WebGL2 单文件 1.4MB），无需 Unity 即可秒开模型 3D 视图、检查面数与性能评级（PC Performance Rank）、浏览全部材质与表情变形键（BlendShapes）、一键导出高清 PNG 贴图。支持拖拽打开，内置中/英/日/韩四国语言切换。
- **日本語**：Unity 不要・完全オフラインの VRChat `.vrca` アバター 3D モデル ビューアー ＆ パフォーマンス チェック ツール（Rust + WebGL2 単一実行ファイル）。ドラッグ＆ドロップだけで 3D プレビュー、ポリゴン数・メッシュ・マテリアル・シェイプキー（BlendShape）・テクスチャ VRAM 確認、PNG テクスチャ 書き出し が可能です。
- **한국어**：Unity 없이 완전 오프라인으로 실행되는 VRChat `.vrca` 아바타 3D 모델 뷰어 및 성능 검사기 (Rust + WebGL2 단일 실행 파일). `.vrca` 파일을 드래그하여 3D 미리보기, 폴리곤 수·메시·머티리얼·블렌드셰이프·텍스처 VRAM 확인 및 고화질 PNG 텍스처 내보내기를 바로 할 수 있습니다.

</details>
