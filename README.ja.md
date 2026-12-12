<p align="center">
  <a href="./README.zh-CN.md"><img src="./assets/badges/lang-zh.svg" alt="简体中文" height="34"></a>&nbsp;
  <a href="./README.md"><img src="./assets/badges/lang-en.svg" alt="English" height="34"></a>&nbsp;
  <a href="./README.ja.md"><img src="./assets/badges/lang-ja-active.svg" alt="日本語" height="34"></a>&nbsp;
  <a href="./README.ko.md"><img src="./assets/badges/lang-ko.svg" alt="한국어" height="34"></a>
</p>

<p align="center">
  <a href="https://github.com/pig1797/vrca-3d-viewer/releases/latest/download/VRCA-3D-Viewer.exe"><img src="./assets/badges/download-exe-ja.svg" alt="VRCA-3D-Viewer.exe をダウンロード" height="50"></a>
</p>

> [!TIP]
> 上の青いボタンから **VRCA-3D-Viewer.exe** を直接ダウンロードして実行してください（右上の緑色 **Code → Download ZIP** はソースコード用です）。

# VRCA 3D Viewer · VRChat アバター 3D ビューアー

**原作者：眠川 (Mianchuan) · ライセンス：AGPL-3.0-only**

> [!NOTE]
> **開発ステータス**：本プロジェクトは現在、趣味で試作している実験版です。シェーダー表現・透過/法線・ホイール FX の再現など未完成な点や Unity との差異がまだ多く残っています。今後、時間があるときに少しずつ改善していく予定です。

**単一実行ファイル・完全オフライン** の純 Rust + WebView2 + WebGL2 製 VRChat `.vrca` アバター 3D モデル ビューアー ＆ パフォーマンス チェック ツールです。

**Unity エディタ・AssetStudio・Electron・Python は一切不要**。`.vrca` ファイルをドラッグ＆ドロップするだけで 3D プレビュー、パフォーマンス ランク 確認、テクスチャ PNG 書き出しができます。

## 主な機能

- **純 Rust による UnityFS / SerializedFile ネイティブ解析**：LZ4 / LZMA 圧縮された `.vrca`、`Mesh`（頂点・法線・UV・`.resS`）、`SkinnedMeshRenderer`、`Transform` 階層、`Material`、`Texture2D` を高速解析。
- **完全オフライン WebGL2 3D ビューポート**：外部 CDN 不使用。回転・パン・ズーム・自動フレーミング、テクスチャ / クレイ / ワイヤーフレーム表示、グリッド・自動回転、メッシュ単位の表示切替・ハイライトに対応。
- **VRChat PC パフォーマンス チェック**：ポリゴン（三角面）数、頂点数、メッシュ数、マテリアル スロット数、ボーン数、シェイプキー（BlendShapes）数、テクスチャ VRAM 推定値、PC Performance Rank（`Excellent` ～ `Very Poor`）を一目で確認。
- **テクスチャ 一覧 ＆ PNG 書き出し**：DXT1 / DXT5 / BC7 / ETC / ASTC / Crunch / RGBA32 形式を内蔵デコーダで展開し、サムネイル一覧とワンクリック PNG 保存に対応。
- **4 言語リアルタイム切替**：アプリ内で **中文 / English / 日本語 / 한국어** をいつでも切替可能。
- **単一ファイル ポータブル（約 1.44 MB）**：静的 CRT リンク（`/MT`）、読み取り専用で元の `.vrca` を変更しません。

## クイックスタート（Windows x64）

1. 上部の青い **ダウンロード** ボタン（または [Releases](https://github.com/pig1797/vrca-3d-viewer/releases/latest)）から `VRCA-3D-Viewer.exe` を取得します。
2. ダブルクリックで起動します（Windows 10/11 標準の Edge WebView2 を使用）。
3. `.vrca` ファイルをウィンドウへドラッグ＆ドロップするか、**開く (.vrca)** ボタンで読み込みます。

### CLI 検査モード

```powershell
.\VRCA-3D-Viewer.exe --self-test
.\VRCA-3D-Viewer.exe --inspect "C:\path\to\avatar.vrca"
```

## ソースからビルド

```powershell
cargo build --release
```

## 関連ツール（Mianchuan VRChat Pure-Rust シリーズ）

- [mianchuan-vrc-hotupload](https://github.com/pig1797/mianchuan-vrc-hotupload) — Unity 不要 VRChat アバター・ワールド アップローダー
- [vrca-local-analyzer](https://github.com/pig1797/vrca-local-analyzer) — オフライン `.vrca` パスワード ロック解析 ＆ 解除ツール
- [vrca-3d-viewer](https://github.com/pig1797/vrca-3d-viewer) — オフライン `.vrca` 3D モデル ビューアー *（本リポジトリ）*

## ライセンスとクレジット

- [AGPL-3.0-only](./LICENSE) ライセンスで公開されています。サードパーティ一覧は [THIRD-PARTY.md](./THIRD-PARTY.md) を参照してください。
- 再配布・改変時は **原作者：眠川 (Mianchuan)** の表記と AGPL-3.0 条件を保持してください。
