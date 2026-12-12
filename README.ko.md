<p align="center">
  <a href="./README.zh-CN.md"><img src="./assets/badges/lang-zh.svg" alt="简体中文" height="34"></a>&nbsp;
  <a href="./README.md"><img src="./assets/badges/lang-en.svg" alt="English" height="34"></a>&nbsp;
  <a href="./README.ja.md"><img src="./assets/badges/lang-ja.svg" alt="日本語" height="34"></a>&nbsp;
  <a href="./README.ko.md"><img src="./assets/badges/lang-ko-active.svg" alt="한국어" height="34"></a>
</p>

<p align="center">
  <a href="https://github.com/pig1797/vrca-3d-viewer/releases/latest/download/VRCA-3D-Viewer.exe"><img src="./assets/badges/download-exe-ko.svg" alt="VRCA-3D-Viewer.exe 바로 다운로드" height="50"></a>
</p>

> [!TIP]
> 위 파란색 버튼을 눌러 **VRCA-3D-Viewer.exe** 를 바로 다운로드해 실행하세요 (오른쪽 위 초록색 **Code → Download ZIP** 은 소스코드입니다).

# VRCA 3D Viewer · VRChat 아바타 3D 뷰어

**원작자: Mianchuan (眠川) · 라이선스: AGPL-3.0-only**

> [!NOTE]
> **안내**: 이 프로젝트는 현재 재미 삼아 만들어 보고 있는 초기 실험 버전입니다. 셰이더 렌더링, 투명/노멀 처리, 휠 FX 시뮬레이션 등 아직 부족한 부분과 Unity 와의 차이가 많으며, 추후 여유가 될 때 점차 최적화할 예정입니다.

**단일 실행 파일, 100% 오프라인**으로 동작하는 순수 Rust + WebView2 + WebGL2 기반 VRChat `.vrca` 아바타 3D 모델 뷰어 및 성능 검사기입니다.

**Unity 에디터, AssetStudio, Electron, Python 없이** `.vrca` 파일을 창에 끌어다 놓으면 즉시 3D 모델을 미리 보고, 성능 등급 확인과 고화질 PNG 텍스처 내보내기를 할 수 있습니다.

## 주요 기능

- **순수 Rust UnityFS / SerializedFile 네이티브 파서**: LZ4 / LZMA 압축 `.vrca` 번들, `Mesh`(정점/노멀/UV/`.resS`), `SkinnedMeshRenderer`, `Transform` 계층, `Material`, `Texture2D` 를 빠르게 추출합니다.
- **100% 오프라인 WebGL2 3D 뷰포트**: 외부 CDN 없이 회전·이동·확대/축소·자동 프레이밍, 텍스처 / 클레이 / 와이어프레임 모드, 바닥 그리드, 자동 회전, 메시별 표시/숨김 및 하이라이트를 지원합니다.
- **VRChat PC 성능 검사기**: 폴리곤(삼각형) 수, 정점 수, 메시 수, 머티리얼 슬롯, 본(Bone) 수, 블렌드셰이프(BlendShapes) 수, 텍스처 VRAM 추정치(MB), PC Performance Rank(`Excellent` ~ `Very Poor`)를 한눈에 확인합니다.
- **텍스처 갤러리 및 PNG 내보내기**: DXT1 / DXT5 / BC7 / ETC / ASTC / Crunch / RGBA32 포맷을 내장 디코더로 복원하여 썸네일 미리보기와 원클릭 원본 PNG 저장을 지원합니다.
- **4개 국어 실시간 전환**: 앱 내에서 **中文 / English / 日本語 / 한국어** 를 즉시 전환할 수 있습니다.
- **단일 파일 포터블 (~1.44 MB)**: 정적 CRT(`/MT`), 읽기 전용 동작으로 원본 `.vrca` 파일을 절대 수정하지 않습니다.

## 빠른 시작 (Windows x64)

1. 상단의 파란색 **다운로드** 버튼(또는 [Releases](https://github.com/pig1797/vrca-3d-viewer/releases/latest))에서 `VRCA-3D-Viewer.exe` 를 받으세요.
2. 더블클릭으로 실행합니다 (Windows 10/11 기본 내장 Edge WebView2 사용).
3. `.vrca` 파일을 창으로 드래그 앤 드롭하거나 **열기 (.vrca)** 버튼을 눌러 바로 확인하세요.

### CLI 검사 모드

```powershell
.\VRCA-3D-Viewer.exe --self-test
.\VRCA-3D-Viewer.exe --inspect "C:\path\to\avatar.vrca"
```

## 소스에서 빌드

```powershell
cargo build --release
```

## 관련 프로젝트 (Mianchuan VRChat Pure-Rust 3종 세트)

- [mianchuan-vrc-hotupload](https://github.com/pig1797/mianchuan-vrc-hotupload) — Unity 없는 VRChat 아바타·월드 핫 업로드 도구
- [vrca-local-analyzer](https://github.com/pig1797/vrca-local-analyzer) — 오프라인 `.vrca` 비밀번호 잠금 분석 및 해제 도구
- [vrca-3d-viewer](https://github.com/pig1797/vrca-3d-viewer) — 오프라인 `.vrca` 3D 모델 뷰어 *(현재 저장소)*

## 라이선스 및 저작자 표시

- [AGPL-3.0-only](./LICENSE) 라이선스를 따릅니다. 서드파티 크레이트 목록은 [THIRD-PARTY.md](./THIRD-PARTY.md) 를 참고하세요.
- 재배포 및 수정 시 **원작자: Mianchuan (眠川)** 표기와 AGPL-3.0 조항을 유지해야 합니다.
