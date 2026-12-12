<p align="center">
  <a href="./README.zh-CN.md"><img src="./assets/badges/lang-zh-active.svg" alt="简体中文" height="34"></a>&nbsp;
  <a href="./README.md"><img src="./assets/badges/lang-en.svg" alt="English" height="34"></a>&nbsp;
  <a href="./README.ja.md"><img src="./assets/badges/lang-ja.svg" alt="日本語" height="34"></a>&nbsp;
  <a href="./README.ko.md"><img src="./assets/badges/lang-ko.svg" alt="한국어" height="34"></a>
</p>

<p align="center">
  <a href="https://github.com/pig1797/vrca-3d-viewer/releases/latest/download/VRCA-3D-Viewer.exe"><img src="./assets/badges/download-exe-zh.svg" alt="直接下载 VRCA-3D-Viewer.exe" height="50"></a>
</p>

> [!TIP]
> **不会用 GitHub？** 直接点上方蓝色按钮下载 **VRCA-3D-Viewer.exe** 双击运行即可（**不要**点右上角绿色 **Code → Download ZIP** 下载源码）。

# VRCA 3D Viewer · VRChat 模型 3D 离线预览器

**原作者：眠川 (Mianchuan) · 开源协议：AGPL-3.0-only**

> [!NOTE]
> **说明**：本项目目前只是随手改着玩的早期实验版，着色渲染、透明/法线细节与轮盘 FX 模拟等地方还存在不少问题，与 Unity 实际效果会有差异，后续有空可能会继续优化。

一款 **纯 Rust + WebView2 + WebGL2、100% 离线单文件** 的 VRChat `.vrca` 模型 3D 预览、贴图导出与性能体检工具。

**无需安装 Unity、AssetStudio、Electron 或 Python**，把 `.vrca` 拖进窗口即可秒看 3D 模型、检查面数和性能评级、一键导出高清 PNG 贴图。

## 核心特性

- **纯 Rust 原生解析 UnityFS**：直接解析 LZ4 / LZMA 压缩的 `.vrca` 包、`SerializedFile` TypeTree、`Mesh`（顶点/法线/UV/子网格/`.resS` 流式数据）、`SkinnedMeshRenderer` / `MeshRenderer`、`Transform` 层级、`Material` 与 `Texture2D`。
- **100% 离线 WebGL2 3D 视口**：零外网 CDN 依赖。支持左键旋转、右键平移、滚轮缩放、一键重置视角，支持贴图 / 素模 / 线框三种渲染模式、地面网格开关、自动旋转，以及左侧网格列表逐项显隐与高亮定位。
- **VRChat PC 性能体检**：实时统计三角面数、顶点数、蒙皮/静态网格数、材质槽、骨骼数、变形键（BlendShapes）数、贴图显存估算（MB）以及 VRChat PC 性能评级（`Excellent` → `Very Poor`）。
- **贴图画廊与 PNG 导出**：内置 `texture2ddecoder` 原生解码 DXT1 / DXT5 / BC7 / ETC / ASTC / Crunch / RGBA32 等 Unity 贴图格式，支持缩略图预览与一键导出原图 PNG。
- **内置四国语言实时切换**：界面顶部随时切换 **中文 / English / 日本語 / 한국어**，首次打开自动匹配系统语言。
- **单文件绿色便携（~1.44 MB）**：静态链接 `/MT`，无第三方 DLL 依赖，纯只读解析，绝不修改原 `.vrca` 文件。

## 快速开始（Windows x64）

1. 点击顶部蓝色 **直接下载 .EXE** 按钮（或前往 [Releases 页面](https://github.com/pig1797/vrca-3d-viewer/releases/latest)）。
2. 双击运行 `VRCA-3D-Viewer.exe`（基于 Windows 10/11 自带 Edge WebView2）。
3. 将任意 `.vrca` 文件拖入窗口，或点击右上角 **打开 .vrca** 即可预览。

### 命令行体检模式

```powershell
# 自检
.\VRCA-3D-Viewer.exe --self-test

# 命令行无界面解析 .vrca 并输出 JSON 统计（只读）
.\VRCA-3D-Viewer.exe --inspect "D:\path\to\avatar.vrca"
```

## 从源码编译

需要 Rust 工具链（`stable-x86_64-pc-windows-msvc`）。

```powershell
cargo build --release
# 编译产物：target\release\vrca-3d-viewer.exe
```

## 眠川 VRChat 纯 Rust 单文件工具全家桶

- [mianchuan-vrc-hotupload](https://github.com/pig1797/mianchuan-vrc-hotupload) — VRChat 模型与世界免 Unity 热上传工具
- [vrca-local-analyzer](https://github.com/pig1797/vrca-local-analyzer) — VRCA 模型密码锁离线逆向分析与无损去锁工具
- [vrca-3d-viewer](https://github.com/pig1797/vrca-3d-viewer) — VRCA 模型 3D 离线预览器与贴图/性能体检工具 *（本仓库）*

## 开源协议与署名

- 本项目基于 [AGPL-3.0-only](./LICENSE) 开源。
- 第三方依赖库及协议详见 [THIRD-PARTY.md](./THIRD-PARTY.md)。
- 任何二次分发、修改或再打包均须保留 **原作者：眠川 (Mianchuan)** 署名并遵守 AGPL-3.0 协议。
