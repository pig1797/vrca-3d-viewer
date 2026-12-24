pub const INDEX_HTML: &str = r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>VRCA 3D Viewer</title>
<style>
:root {
  --bg: #0f1218;
  --panel: #161b24;
  --panel2: #1d2431;
  --border: #2a3345;
  --text: #e6ebf5;
  --muted: #8b96aa;
  --accent: #38bdf8;
  --accent-strong: #0ea5e9;
  --ok: #2ecc71;
  --warn: #eab308;
  --err: #ef4444;
  --radius: 6px;
  --font-ui: "Segoe UI", "Microsoft YaHei UI", "Yu Gothic UI", "Malgun Gothic", sans-serif;
  --font-mono: Consolas, "Microsoft YaHei UI", "Yu Gothic UI", "Malgun Gothic", monospace;
}
* { box-sizing: border-box; }
html, body {
  margin: 0; padding: 0; height: 100%; width: 100%; overflow: hidden;
  background: var(--bg); color: var(--text);
  font-family: var(--font-ui); font-size: 13px;
}
.shell { display: flex; flex-direction: column; height: 100vh; width: 100vw; }
.topbar {
  height: 46px; background: var(--panel); border-bottom: 1px solid var(--border);
  display: flex; align-items: center; justify-content: space-between; padding: 0 12px; gap: 12px;
  flex-shrink: 0;
}
.brand { display: flex; align-items: center; gap: 8px; font-weight: 700; font-size: 14px; white-space: nowrap; }
.top-mid { display: flex; align-items: center; gap: 8px; flex: 1; max-width: 640px; min-width: 0; }
.file-pill {
  flex: 1; min-width: 0; background: var(--bg); border: 1px solid var(--border); border-radius: var(--radius);
  padding: 5px 10px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  font-family: var(--font-mono); font-size: 12px;
}
.lang-bar { display: flex; gap: 4px; flex-shrink: 0; }
.lang-btn {
  background: transparent; color: var(--muted); border: 1px solid var(--border);
  border-radius: var(--radius); padding: 4px 8px; font-size: 11.5px; cursor: pointer; font-family: inherit;
}
.lang-btn:hover { color: var(--text); border-color: var(--accent); }
.lang-btn.active { background: rgba(56,189,248,.16); border-color: var(--accent); color: #fff; font-weight: 600; }
button {
  background: var(--panel2); color: var(--text); border: 1px solid var(--border);
  border-radius: var(--radius); padding: 5px 10px; cursor: pointer; font-size: 12px; white-space: nowrap;
  font-family: inherit;
}
button:hover:not(:disabled) { border-color: var(--accent); color: #fff; }
button.primary { background: var(--accent-strong); border-color: var(--accent); color: #fff; font-weight: 600; }
button.primary:hover:not(:disabled) { background: #0284c7; border-color: #7dd3fc; }
button.toggled { background: rgba(56,189,248,.22); border-color: var(--accent); color: #fff; }
button:disabled { opacity: .45; cursor: not-allowed; }

.workspace {
  flex: 1; min-height: 0; display: grid;
  grid-template-columns: 270px minmax(0, 1fr) 330px;
}
.pane {
  background: var(--panel); display: flex; flex-direction: column; min-height: 0;
  border-right: 1px solid var(--border);
}
.pane.right { border-right: none; border-left: 1px solid var(--border); }
.pane-head {
  padding: 9px 12px; border-bottom: 1px solid var(--border);
  display: flex; align-items: center; justify-content: space-between; gap: 8px; font-weight: 600;
}
.pane-search { padding: 8px 10px; border-bottom: 1px solid var(--border); }
.pane-search input {
  width: 100%; background: var(--bg); color: var(--text); border: 1px solid var(--border);
  border-radius: var(--radius); padding: 5px 9px; font-size: 12px; outline: none; font-family: inherit;
}
.pane-search input:focus { border-color: var(--accent); }
.pane-body { flex: 1; overflow-y: auto; padding: 8px; }

.viewport-wrap {
  position: relative; background: var(--bg);
  min-width: 0; min-height: 0; overflow: hidden;
}
#glCanvas { width: 100%; height: 100%; display: block; cursor: grab; }
#glCanvas:active { cursor: grabbing; }
.vp-toolbar {
  position: absolute; top: 10px; left: 10px; right: 10px;
  display: flex; align-items: center; justify-content: space-between; gap: 6px; flex-wrap: wrap;
  z-index: 5; pointer-events: none;
}
.vp-toolbar > * { pointer-events: auto; }
.vp-group { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
.seg-group {
  display: inline-flex; border: 1px solid var(--border); border-radius: var(--radius);
  overflow: hidden; background: var(--panel);
}
.seg-group button {
  border: none; border-right: 1px solid var(--border); border-radius: 0;
  background: transparent; padding: 5px 9px;
}
.seg-group button:last-child { border-right: none; }
.seg-group button.toggled { background: rgba(56,189,248,.22); color: #fff; }
.vp-empty {
  position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center;
  text-align: center; gap: 10px; padding: 24px; color: var(--muted);
}
.vp-empty h2 { margin: 0; color: var(--text); font-size: 15px; font-weight: 600; }
.vp-empty.is-error h2 { color: var(--err); }
.vp-empty-msg {
  max-width: 460px; font-family: var(--font-mono); font-size: 12px; color: var(--muted);
  word-break: break-word; white-space: pre-wrap;
}
.vp-loading {
  position: absolute; inset: 0; display: none; align-items: center; justify-content: center;
  background: rgba(15,18,24,.84); z-index: 20; font-size: 13.5px; font-weight: 600; color: #fff;
}
.vp-loading.show { display: flex; }

.hier-body { flex: 1; overflow-y: auto; padding: 2px 0; background: var(--panel); }
.mesh-row {
  display: flex; align-items: center; gap: 3px; height: 22px; line-height: 22px;
  padding-right: 8px; cursor: pointer; user-select: none; position: relative;
  border-left: 2px solid transparent;
}
.mesh-row:hover { background: rgba(255,255,255,.06); }
.mesh-row.sel { background: rgba(56,189,248,.20); border-left-color: var(--accent); color: #fff; }
.mesh-row.off .mesh-name { color: var(--muted); font-style: italic; text-decoration: line-through; }
.vis-gutter {
  width: 24px; height: 22px; display: inline-flex; align-items: center; justify-content: center;
  flex-shrink: 0; border-right: 1px solid rgba(255,255,255,.06); cursor: pointer;
}
.vis-gutter:hover { background: rgba(255,255,255,.10); }
.vis-ico { width: 13px; height: 13px; display: block; }
.vis-ico.on { color: var(--accent); }
.vis-ico.off { color: var(--err); }
.tree-indent { display: inline-flex; align-items: center; height: 22px; flex-shrink: 0; }
.tree-guide { width: 8px; height: 22px; border-left: 1px solid rgba(255,255,255,.08); margin-left: 2px; flex-shrink: 0; }
.tree-arrow {
  width: 14px; height: 22px; display: inline-flex; align-items: center; justify-content: center;
  color: var(--muted); font-size: 9px; flex-shrink: 0;
}
.tree-arrow:hover { color: #fff; }
.tree-ico {
  width: 14px; height: 14px; display: inline-flex; align-items: center; justify-content: center;
  flex-shrink: 0; margin-right: 2px;
}
.mesh-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; color: var(--text); }
.mesh-row.sel .mesh-name { color: #fff; font-weight: 500; }
.hier-footer {
  border-top: 1px solid var(--border); padding: 6px 10px; background: var(--panel);
  font-size: 11.5px; color: var(--muted); display: flex; align-items: center; gap: 6px; min-height: 28px;
}
.hier-footer input[type=checkbox] { accent-color: var(--accent); cursor: pointer; }
.hier-tools {
  display: flex; align-items: center; gap: 5px; margin-top: 6px;
}
.hier-tools button {
  flex: 1; padding: 3px 6px; font-size: 11px; border-radius: 5px;
}

/* VRChat Radial Wheel Side Panel */
.wheel-overlay {
  position: absolute; right: 10px; top: 50px; bottom: 10px; z-index: 15;
  display: none; flex-direction: column; align-items: center; gap: 8px;
  background: var(--panel);
  border: 1px solid var(--border); border-radius: var(--radius); padding: 10px;
  width: 268px; max-width: calc(100% - 20px); overflow-y: auto;
}
.wheel-overlay.show { display: flex; }
.wheel-head {
  width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 6px;
  font-size: 12px; font-weight: 600; color: var(--text);
}
.wheel-crumb {
  font-size: 11.5px; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1;
}
.wheel-svg { width: 100%; max-width: 236px; height: auto; aspect-ratio: 1 / 1; user-select: none; }
.wheel-slice { cursor: pointer; transition: filter .12s; }
.wheel-slice:hover { filter: brightness(1.18); }
.wheel-radial-bar {
  width: 100%; display: none; align-items: center; gap: 8px;
  background: var(--panel2); border: 1px solid var(--border); border-radius: var(--radius); padding: 6px 10px;
  font-size: 11px;
}
.wheel-radial-bar.show { display: flex; }
.wheel-radial-bar input[type=range] { flex: 1; accent-color: var(--accent); }
.fx-direct-list {
  width: 100%; flex: 1; min-height: 0; overflow-y: auto; display: none; flex-direction: column; gap: 6px;
}
.fx-direct-list.show { display: flex; }
.fx-param-card {
  background: var(--panel2); border: 1px solid var(--border); border-radius: var(--radius); padding: 6px 8px;
}
.fx-param-name { font-size: 11.5px; font-weight: 600; color: var(--text); margin-bottom: 5px; word-break: break-all; }
.fx-param-vals { display: flex; flex-wrap: wrap; gap: 4px; }
.fx-val-btn {
  padding: 2px 8px; font-size: 11px; border-radius: 4px; background: var(--bg);
  border: 1px solid var(--border); color: var(--muted); cursor: pointer;
}
.fx-val-btn.on { background: rgba(56,189,248,.22); border-color: var(--accent); color: #fff; font-weight: 600; }

.tabs { display: grid; grid-template-columns: repeat(4, 1fr); border-bottom: 1px solid var(--border); }
.tab-btn {
  background: transparent; border: none; border-bottom: 2px solid transparent; border-radius: 0;
  padding: 9px 4px; font-size: 12px; color: var(--muted); cursor: pointer;
}
.tab-btn.active { color: #fff; border-bottom-color: var(--accent); font-weight: 600; }
.tab-page { display: none; }
.tab-page.active { display: block; }

.rank-row {
  background: var(--panel2); border: 1px solid var(--border); border-radius: var(--radius);
  padding: 10px 12px; margin-bottom: 10px;
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
}
.rank-val { font-weight: 700; font-size: 14px; }
.rank-Excellent { color: #4ade80; }
.rank-Good { color: #34d399; }
.rank-Medium { color: #facc15; }
.rank-Poor { color: #fb923c; }
.rank-VeryPoor { color: #f87171; }

.stat-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.stat-box {
  background: var(--panel2); border: 1px solid var(--border); border-radius: var(--radius); padding: 8px 10px;
}
.stat-k { font-size: 11px; color: var(--muted); }
.stat-v { font-size: 13.5px; font-weight: 700; margin-top: 2px; font-family: var(--font-mono); }

.tex-bar { display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }
.tex-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.tex-card {
  background: var(--panel2); border: 1px solid var(--border); border-radius: var(--radius); overflow: hidden;
  display: flex; flex-direction: column;
}
.tex-card img { width: 100%; aspect-ratio: 1 / 1; object-fit: contain; background: var(--bg); display: block; }
.tex-meta { padding: 6px 8px; font-size: 11px; }
.tex-name { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.tex-sub { color: var(--muted); font-size: 10.5px; margin-top: 2px; font-family: var(--font-mono); }

.mat-row {
  display: flex; align-items: center; gap: 8px; padding: 7px 8px;
  background: var(--panel2); border: 1px solid var(--border); border-radius: var(--radius); margin-bottom: 6px;
}
.swatch { width: 18px; height: 18px; border-radius: 4px; border: 1px solid rgba(255,255,255,.3); flex-shrink: 0; }
.bs-group { margin-bottom: 10px; }
.bs-title { font-weight: 600; color: var(--accent); margin-bottom: 4px; font-size: 12px; }
.bs-pill {
  display: inline-block; background: var(--panel2); border: 1px solid var(--border);
  border-radius: 4px; padding: 2px 7px; margin: 2px; font-size: 11px; font-family: var(--font-mono);
}
.toast {
  position: fixed; right: 16px; bottom: 16px; background: var(--panel2); border: 1px solid var(--accent);
  color: #fff; padding: 9px 14px; border-radius: var(--radius); display: none; z-index: 99;
}
.toast.show { display: block; }
.toast.err { border-color: var(--err); }
.drop-mask {
  position: fixed; inset: 10px; border-radius: var(--radius);
  background: rgba(15,18,24,.92); border: 2px dashed var(--accent);
  display: none; align-items: center; justify-content: center;
  font-size: 16px; font-weight: 600; color: var(--accent); z-index: 999; pointer-events: none;
}
.drop-mask.show { display: flex; }
</style>
</head>
<body>
<div class="drop-mask" id="dropMask">松开鼠标载入 .vrca 模型文件</div>
<div class="shell">
  <header class="topbar">
    <div class="brand">
      <span>VRCA 3D Viewer</span>
    </div>
    <div class="top-mid">
      <button class="primary" id="btnOpen">打开 .vrca</button>
      <div class="file-pill" id="filePill" title="">拖入 .vrca 文件，或点击「打开 .vrca」</div>
    </div>
    <div class="lang-bar" id="langBar">
      <button class="lang-btn" data-lang="zh">中文</button>
      <button class="lang-btn" data-lang="en">EN</button>
      <button class="lang-btn" data-lang="ja">日本語</button>
      <button class="lang-btn" data-lang="ko">한국어</button>
    </div>
  </header>

  <div class="workspace">
    <aside class="pane">
      <div class="pane-head">
        <span>场景层级</span>
        <span id="meshCount" style="color:var(--muted);font-size:11px">0</span>
      </div>
      <div class="pane-search">
        <input id="meshSearch" type="text" placeholder="搜索节点 / 网格名称..." />
        <div class="hier-tools">
          <button id="btnHierAll" class="toggled">全部节点</button>
          <button id="btnHierMesh">仅含网格</button>
          <button id="btnHierFold">折叠</button>
        </div>
      </div>
      <div class="hier-body" id="meshList">
        <div style="color:var(--muted);padding:12px">尚未载入模型。</div>
      </div>
      <div class="hier-footer" id="hierFooter">未选中物体</div>
    </aside>

    <main class="viewport-wrap">
      <canvas id="glCanvas"></canvas>
      <div class="vp-toolbar">
        <div class="vp-group">
          <div class="seg-group">
            <button id="btnModeAuto" class="toggled">自动材质</button>
            <button id="btnModeToon">强制二次元</button>
            <button id="btnModePbr">强制 PBR</button>
            <button id="btnModeClay">白模</button>
          </div>
          <button id="btnWire">线框</button>
          <button id="btnGrid" class="toggled">网格地面</button>
          <button id="btnSpin">自动旋转</button>
          <button id="btnResetCam">重置视角</button>
          <button id="btnShowAll">全部显示</button>
        </div>
        <button id="btnWheel">轮盘操控 (R)</button>
      </div>
      <div class="wheel-overlay" id="wheelOverlay">
        <div class="wheel-head">
          <span class="wheel-crumb" id="wheelCrumb">Expression Menu</span>
          <button id="btnWheelTabPie" class="toggled" style="padding:2px 7px;font-size:11px">轮盘</button>
          <button id="btnWheelTabFx" style="padding:2px 7px;font-size:11px">直控</button>
          <button id="btnWheelReset" style="padding:2px 7px;font-size:11px">重置</button>
          <button id="btnWheelClose" style="padding:2px 7px;font-size:11px">✕</button>
        </div>
        <div style="width:100%;display:flex;align-items:center;justify-content:space-between;font-size:11px;color:var(--muted)">
          <label style="display:flex;align-items:center;gap:5px;cursor:pointer">
            <input type="checkbox" id="chkBypassGate" checked style="accent-color:var(--accent)" />
            <span>预览直通（忽略锁/隐藏门禁）</span>
          </label>
          <span id="fxDirectCount"></span>
        </div>
        <svg class="wheel-svg" id="wheelSvg" viewBox="-150 -150 300 300"></svg>
        <div class="fx-direct-list" id="fxDirectList"></div>
        <div id="wheelStatus" style="font-size:11px;color:var(--accent);width:100%;text-align:center;min-height:15px"></div>
        <div class="wheel-radial-bar" id="wheelRadialBar">
          <span id="wheelRadialName" style="max-width:95px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap"></span>
          <input type="range" id="wheelRadialInput" min="0" max="1" step="0.01" value="0" />
          <span id="wheelRadialVal" style="font-family:var(--font-mono);width:34px;text-align:right">0%</span>
        </div>
      </div>
      <div class="vp-empty" id="vpEmpty">
        <h2 id="vpEmptyTitle">拖入 .vrca 文件开始预览</h2>
        <div class="vp-empty-msg" id="vpEmptyMsg"></div>
        <button class="primary" id="btnEmptyOpen">打开 .vrca</button>
      </div>
      <div class="vp-loading" id="vpLoading">正在解析 UnityFS 网格与贴图...</div>
    </main>

    <aside class="pane right">
      <div class="tabs">
        <button class="tab-btn active" data-tab="stats">体检</button>
        <button class="tab-btn" data-tab="textures">贴图</button>
        <button class="tab-btn" data-tab="materials">材质</button>
        <button class="tab-btn" data-tab="shapes">变形键</button>
      </div>
      <div class="pane-body">
        <div class="tab-page active" id="tab-stats">
          <div style="color:var(--muted);padding:12px">载入 .vrca 后显示 VRChat 性能评级与统计。</div>
        </div>
        <div class="tab-page" id="tab-textures">
          <div style="color:var(--muted);padding:12px">暂无贴图。</div>
        </div>
        <div class="tab-page" id="tab-materials">
          <div style="color:var(--muted);padding:12px">暂无材质。</div>
        </div>
        <div class="tab-page" id="tab-shapes">
          <div style="color:var(--muted);padding:12px">暂无 BlendShapes。</div>
        </div>
      </div>
    </aside>
  </div>
</div>
<div class="toast" id="toast"></div>

<script>
(() => {
  let reqId = 1;
  const pending = new Map();
  function ipcCall(cmd, payload) {
    return new Promise((resolve, reject) => {
      const id = reqId++;
      pending.set(id, { resolve, reject });
      window.ipc.postMessage(JSON.stringify({ id, cmd, payload: payload || {} }));
    });
  }
  window.__onIpcResp = (id, ok, data) => {
    const p = pending.get(id);
    if (!p) return;
    pending.delete(id);
    if (ok) p.resolve(data);
    else p.reject(new Error(typeof data === "string" ? data : JSON.stringify(data)));
  };
  window.__onIpcEv = (ev, data) => {
    if (ev === "drag_hover") {
      document.getElementById("dropMask").classList.toggle("show", !!(data && data.hover));
    }
    if (ev === "drop_invalid") {
      toast(tr("仅支持 .vrca 模型文件"), true);
    }
    if (ev === "file_dropped" && data && data.path) loadVrca(data.path);
    if (ev === "snapshot_req" && data && data.path && data.out) {
      loadVrca(data.path).then(() => {
        setTimeout(() => {
          try {
            const durl = canvas.toDataURL("image/png");
            ipcCall("save_snapshot", { out: data.out, data_url: durl });
          } catch (e) {
            ipcCall("save_snapshot", { out: data.out, data_url: "" });
          }
        }, 1600);
      });
    }
  };

  function toast(msg, err) {
    const el = document.getElementById("toast");
    el.textContent = msg;
    el.className = "toast show" + (err ? " err" : "");
    clearTimeout(toast._t);
    toast._t = setTimeout(() => { el.className = "toast"; }, 3500);
  }
  function esc(s) {
    return String(s == null ? "" : s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }
  function fmtBytes(n) {
    if (!n || n < 0) return "-";
    if (n < 1048576) return (n / 1024).toFixed(1) + " KiB";
    return (n / 1048576).toFixed(2) + " MiB";
  }
  function b64ToBytes(b64) {
    const bin = atob(b64);
    const arr = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
    return arr;
  }

  // Tabs
  document.querySelectorAll(".tab-btn").forEach(btn => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".tab-btn").forEach(b => b.classList.toggle("active", b === btn));
      document.querySelectorAll(".tab-page").forEach(p => p.classList.toggle("active", p.id === "tab-" + btn.dataset.tab));
    });
  });

  // WebGL2 Renderer
  const canvas = document.getElementById("glCanvas");
  const gl = canvas.getContext("webgl2", { antialias: true, alpha: true, preserveDrawingBuffer: true });
  let scene = null;
  let glMeshes = [];
  let glTextures = {};
  let whiteTex = null;
  let selectedNodeId = "";
  let selectedMeshSet = new Set();
  let hierMode = "all"; // all | mesh
  let expandedNodes = new Set();
  let hierData = null;
  let renderMode = "auto"; // auto | toon | pbr | clay
  let showWire = false;
  let showGrid = true;
  let autoSpin = false;

  const cam = { yaw: 0.35, pitch: 0.18, dist: 2.2, tx: 0, ty: 0.85, tz: 0, baseDist: 2.2, baseTy: 0.85 };
  let dragMode = null, lastX = 0, lastY = 0;

  function compileShader(type, src) {
    const s = gl.createShader(type);
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
    return s;
  }
  function makeProgram(vs, fs) {
    const p = gl.createProgram();
    gl.attachShader(p, compileShader(gl.VERTEX_SHADER, vs));
    gl.attachShader(p, compileShader(gl.FRAGMENT_SHADER, fs));
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
    return p;
  }

  const meshProg = makeProgram(`#version 300 es
    precision highp float;
    layout(location=0) in vec3 aPos;
    layout(location=1) in vec3 aNorm;
    layout(location=2) in vec2 aUv;
    uniform mat4 uMvp;
    uniform mat4 uView;
    out vec3 vNorm;
    out vec2 vUv;
    out vec3 vWorldPos;
    out mat3 vViewRot;
    void main() {
      vWorldPos = aPos;
      vNorm = normalize(aNorm);
      vUv = aUv;
      vViewRot = mat3(uView);
      gl_Position = uMvp * vec4(aPos, 1.0);
    }`, `#version 300 es
    precision highp float;
    in vec3 vNorm;
    in vec2 vUv;
    in vec3 vWorldPos;
    in mat3 vViewRot;
    uniform sampler2D uTex;
    uniform sampler2D uBumpTex;
    uniform sampler2D uMatCapTex;
    uniform sampler2D uEmissionTex;
    uniform sampler2D uAlphaMaskTex;
    uniform int uHasBump;
    uniform float uBumpScale;
    uniform int uHasMatCap;
    uniform vec4 uMatCapColor;
    uniform float uMatCapBlend;
    uniform int uHasEmission;
    uniform vec3 uEmissionColor;
    uniform int uHasAlphaMask;
    uniform int uAlphaMaskMode;
    uniform vec3 uShadowColor;
    uniform float uShadowBorder;
    uniform float uShadowBlur;
    uniform float uMetallic;
    uniform float uSmoothness;
    uniform float uAlphaCutoff;
    uniform int uCutout;
    uniform int uTransparent;
    uniform int uIsGlass;
    uniform vec4 uColor;
    uniform int uMode; // 0=toon, 1=clay, 2=wire, 3=pbr
    uniform vec3 uCamPos;
    uniform float uHighlight;
    out vec4 fragColor;

    vec3 toLinear(vec3 c) { return pow(max(c, vec3(0.0)), vec3(2.2)); }
    vec3 acesTone(vec3 x) {
      return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
    }

    vec3 applyNormalMap(vec3 N, vec3 pos, vec2 uv) {
      vec4 m = texture(uBumpTex, uv);
      vec2 xy = (m.b < 0.12 || m.a < 0.96) ? (vec2(m.a, m.g) * 2.0 - 1.0) : (m.rg * 2.0 - 1.0);
      xy *= uBumpScale;
      float z = sqrt(max(0.0, 1.0 - dot(xy, xy)));
      vec3 mapN = normalize(vec3(xy, z));
      vec3 dp1 = dFdx(pos);
      vec3 dp2 = dFdy(pos);
      vec2 duv1 = dFdx(uv);
      vec2 duv2 = dFdy(uv);
      vec3 dp2perp = cross(dp2, N);
      vec3 dp1perp = cross(N, dp1);
      vec3 T = dp2perp * duv1.x + dp1perp * duv2.x;
      vec3 B = dp2perp * duv1.y + dp1perp * duv2.y;
      float invmax = inversesqrt(max(dot(T, T), dot(B, B)) + 1e-8);
      mat3 TBN = mat3(T * invmax, B * invmax, N);
      return normalize(TBN * mapN);
    }

    void main() {
      if (uMode == 2) {
        fragColor = vec4(0.22, 0.78, 1.0, 0.85);
        return;
      }
      vec3 n = normalize(vNorm);
      if (!gl_FrontFacing) n = -n;
      if (uHasBump == 1) {
        n = applyNormalMap(n, vWorldPos, vUv);
      }
      vec3 v = normalize(uCamPos - vWorldPos);
      vec3 l1 = normalize(vec3(0.42, 0.78, 0.68));
      vec3 l2 = normalize(vec3(-0.65, 0.30, -0.55));
      float ndl = dot(n, l1);
      float d1 = max(ndl, 0.0);
      float d2 = max(dot(n, l2), 0.0);
      float hemi = 0.5 + 0.5 * n.y;
      float ndv = max(dot(n, v), 0.001);
      float fresnel = pow(1.0 - ndv, 3.5);

      vec4 tex = (uMode == 1) ? vec4(0.84, 0.87, 0.92, 1.0) : (texture(uTex, vUv) * uColor);
      float alpha = tex.a;
      if (uHasAlphaMask == 1 && uMode != 1) {
        float am = texture(uAlphaMaskTex, vUv).r;
        if (uAlphaMaskMode == 1) alpha = am;
        else if (uAlphaMaskMode == 2) alpha *= am;
        else alpha *= am;
      }
      if (uTransparent == 0) {
        float cut = (uCutout == 1) ? max(uAlphaCutoff, 0.15) : 0.04;
        if (alpha < cut) discard;
      } else if (uIsGlass == 0 && alpha < 0.015) {
        discard;
      }

      vec3 albedo = toLinear(tex.rgb);
      vec3 lit;

      if (uMode == 0) {
        // LilToon-inspired Linear Anime Shading
        float halfLam = ndl * 0.5 + 0.5;
        float b = clamp(uShadowBorder, 0.05, 0.95);
        float bl = max(uShadowBlur, 0.04);
        float toonBand = smoothstep(b - bl, b + bl, halfLam);
        vec3 shCol = toLinear(uShadowColor);
        vec3 shade = mix(shCol, vec3(1.0), toonBand);
        lit = albedo * shade * (0.88 + 0.14 * hemi);
        // Subtle specular sheen + soft rim
        vec3 h = normalize(l1 + v);
        float spec = pow(max(dot(n, h), 0.0), mix(16.0, 96.0, uSmoothness)) * (0.06 + 0.28 * uSmoothness);
        lit += vec3(spec) + vec3(0.55, 0.68, 0.92) * (fresnel * 0.10);
      } else if (uMode == 3) {
        // Western / Poiyomi / Unity Standard GGX PBR Shading
        float rough = clamp(1.0 - uSmoothness, 0.06, 0.98);
        float a2 = rough * rough * rough * rough;
        vec3 h = normalize(l1 + v);
        float ndh = max(dot(n, h), 0.0);
        float vdh = max(dot(v, h), 0.0);
        float denom = (ndh * ndh * (a2 - 1.0) + 1.0);
        float D = a2 / (3.14159 * denom * denom + 1e-5);
        vec3 F0 = mix(vec3(0.04), albedo, uMetallic);
        vec3 F = F0 + (1.0 - F0) * pow(1.0 - vdh, 5.0);
        vec3 kD = (vec3(1.0) - F) * (1.0 - uMetallic);
        vec3 specDirect = D * F * 0.25 * d1;
        // Studio environment IBL reflection
        vec3 refl = reflect(-v, n);
        vec3 envCol = mix(vec3(0.14, 0.16, 0.22), vec3(0.58, 0.66, 0.80), clamp(refl.y * 0.5 + 0.5, 0.0, 1.0));
        envCol += vec3(0.85, 0.90, 1.0) * pow(max(dot(refl, l1), 0.0), mix(4.0, 48.0, uSmoothness)) * 0.65;
        vec3 Fenv = F0 + (max(vec3(1.0 - rough), F0) - F0) * pow(1.0 - ndv, 5.0);
        lit = kD * albedo * (0.36 * hemi + 0.85 * d1 + 0.28 * d2) + specDirect + envCol * Fenv * (0.35 + 0.65 * uSmoothness);
      } else {
        // Clay mode
        lit = albedo * (0.45 * hemi + 0.65 * d1 + 0.22 * d2) + vec3(0.45, 0.62, 0.95) * (fresnel * 0.16);
      }

      // View-space Spherical MatCap (LilToon & Poiyomi)
      if (uHasMatCap == 1 && uMode != 1) {
        vec3 vn = normalize(vViewRot * n);
        vec2 mcUv = clamp(vn.xy * 0.49 + 0.5, 0.01, 0.99);
        vec3 mc = toLinear(texture(uMatCapTex, mcUv).rgb * uMatCapColor.rgb);
        lit = mix(lit, lit * (0.65 + 0.65 * mc) + mc * 0.16, clamp(uMatCapBlend, 0.0, 0.75));
      }

      // Self-illumination Emission
      if (uMode != 1 && (uHasEmission == 1 || (uEmissionColor.r + uEmissionColor.g + uEmissionColor.b) > 0.05)) {
        vec3 emTex = (uHasEmission == 1) ? toLinear(texture(uEmissionTex, vUv).rgb) : vec3(1.0);
        lit += emTex * toLinear(max(uEmissionColor, vec3(0.0))) * 0.85;
      }

      // Realistic crystal-clear translucent Glass / Refraction lenses
      float outA = 1.0;
      if (uIsGlass == 1 && uMode != 1) {
        vec3 h = normalize(l1 + v);
        float glint = pow(max(dot(n, h), 0.0), 72.0) * 0.85;
        lit = mix(lit * 0.45, vec3(0.88, 0.94, 1.0), 0.35 + 0.45 * fresnel) + vec3(glint);
        outA = clamp(0.09 + 0.32 * fresnel + glint * 0.4, 0.09, 0.44);
      } else if (uTransparent == 1) {
        outA = clamp(alpha, 0.04, 0.96);
      }

      // ACES Filmic Tone Mapping + Linear -> sRGB
      vec3 finalCol = pow(acesTone(lit * 1.08), vec3(1.0 / 2.2));

      if (uHighlight > 0.5) {
        float selRim = pow(1.0 - ndv, 1.8);
        finalCol = mix(finalCol, vec3(1.0, 0.56, 0.12), 0.22 + 0.55 * selRim);
      }
      fragColor = vec4(finalCol, outA);
    }`);

  const outlineProg = makeProgram(`#version 300 es
    precision highp float;
    layout(location=0) in vec3 aPos;
    layout(location=1) in vec3 aNorm;
    uniform mat4 uMvp;
    uniform float uWidth;
    void main() {
      vec3 p = aPos + normalize(aNorm) * uWidth;
      gl_Position = uMvp * vec4(p, 1.0);
    }`, `#version 300 es
    precision highp float;
    out vec4 fragColor;
    void main() {
      fragColor = vec4(1.0, 0.56, 0.12, 1.0);
    }`);

  const gridProg = makeProgram(`#version 300 es
    precision highp float;
    layout(location=0) in vec3 aPos;
    uniform mat4 uMvp;
    void main() { gl_Position = uMvp * vec4(aPos, 1.0); }`, `#version 300 es
    precision highp float;
    uniform vec4 uCol;
    out vec4 fragColor;
    void main() { fragColor = uCol; }`);

  // Create 1x1 white texture & grid VAO
  whiteTex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, whiteTex);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([255,255,255,255]));

  const gridVerts = [];
  for (let i = -10; i <= 10; i++) {
    const p = i * 0.25;
    gridVerts.push(p, 0, -2.5, p, 0, 2.5, -2.5, 0, p, 2.5, 0, p);
  }
  const gridVao = gl.createVertexArray();
  gl.bindVertexArray(gridVao);
  const gridBuf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, gridBuf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(gridVerts), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);

  function mat4Perspective(fovRad, aspect, near, far) {
    const f = 1.0 / Math.tan(fovRad / 2);
    const nf = 1 / (near - far);
    return new Float32Array([f / aspect, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) * nf, -1, 0, 0, 2 * far * near * nf, 0]);
  }
  function mat4LookAt(ex, ey, ez, tx, ty, tz) {
    let zx = ex - tx, zy = ey - ty, zz = ez - tz;
    let l = Math.hypot(zx, zy, zz) || 1; zx /= l; zy /= l; zz /= l;
    let xx = zz, xy = 0, xz = -zx;
    l = Math.hypot(xx, xy, xz) || 1; xx /= l; xz /= l;
    let yx = zy * xz - zz * xy, yy = zz * xx - zx * xz, yz = zx * xy - zy * xx;
    return new Float32Array([
      xx, yx, zx, 0,
      xy, yy, zy, 0,
      xz, yz, zz, 0,
      -(xx*ex + xy*ey + xz*ez), -(yx*ex + yy*ey + yz*ez), -(zx*ex + zy*ey + zz*ez), 1
    ]);
  }
  function mat4Mul(a, b) {
    const o = new Float32Array(16);
    for (let c = 0; c < 4; c++)
      for (let r = 0; r < 4; r++)
        o[c*4+r] = a[r]*b[c*4] + a[4+r]*b[c*4+1] + a[8+r]*b[c*4+2] + a[12+r]*b[c*4+3];
    return o;
  }

  function clearGpuScene() {
    for (const m of glMeshes) {
      if (m.vao) gl.deleteVertexArray(m.vao);
      for (const b of m.buffers) gl.deleteBuffer(b);
    }
    glMeshes = [];
    for (const k of Object.keys(glTextures)) gl.deleteTexture(glTextures[k]);
    glTextures = {};
  }

  function uploadSceneToGpu(sc) {
    clearGpuScene();
    for (const tex of (sc.textures || [])) {
      const src = tex.render_url || tex.data_url;
      if (!src) continue;
      const t = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([220,220,225,255]));
      glTextures[tex.id] = t;
      const img = new Image();
      img.onload = () => {
        if (!glTextures[tex.id]) return;
        gl.bindTexture(gl.TEXTURE_2D, t);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
      };
      img.src = src;
    }

    for (const m of (sc.meshes || [])) {
      const pos = new Float32Array(b64ToBytes(m.positions_b64).buffer);
      const norm = new Float32Array(b64ToBytes(m.normals_b64).buffer);
      const uv = new Float32Array(b64ToBytes(m.uvs_b64).buffer);
      const vao = gl.createVertexArray();
      gl.bindVertexArray(vao);
      const bufs = [];
      const bindBuf = (loc, data, size) => {
        const b = gl.createBuffer();
        bufs.push(b);
        gl.bindBuffer(gl.ARRAY_BUFFER, b);
        gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
        gl.enableVertexAttribArray(loc);
        gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0);
      };
      bindBuf(0, pos, 3);
      bindBuf(1, norm, 3);
      bindBuf(2, uv, 2);

      const subs = [];
      for (const sm of (m.submeshes || [])) {
        const idx = new Uint32Array(b64ToBytes(sm.indices_b64).buffer);
        const eb = gl.createBuffer();
        bufs.push(eb);
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, eb);
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, idx, gl.STATIC_DRAW);
        subs.push({
          eb,
          count: idx.length,
          shaderKind: sm.shader_kind || "toon",
          color: sm.color || [1,1,1,1],
          texId: sm.texture_id,
          bumpId: sm.bump_texture_id || "",
          bumpScale: sm.bump_scale != null ? sm.bump_scale : 1.0,
          matcapId: sm.matcap_texture_id || "",
          matcapColor: sm.matcap_color || [1,1,1,1],
          matcapBlend: sm.matcap_blend != null ? sm.matcap_blend : 0.0,
          emissionId: sm.emission_texture_id || "",
          emissionColor: sm.emission_color || [0,0,0],
          alphaMaskId: sm.alpha_mask_id || "",
          alphaMaskMode: sm.alpha_mask_mode || 0,
          shadowColor: sm.shadow_color || [0.78, 0.74, 0.82],
          shadowBorder: sm.shadow_border != null ? sm.shadow_border : 0.5,
          shadowBlur: sm.shadow_blur != null ? sm.shadow_blur : 0.15,
          metallic: sm.metallic != null ? sm.metallic : 0.0,
          smoothness: sm.smoothness != null ? sm.smoothness : 0.35,
          alphaCutoff: sm.alpha_cutoff != null ? sm.alpha_cutoff : 0.05,
          cutout: !!sm.cutout,
          transparent: !!sm.transparent,
          isGlass: !!sm.is_glass
        });
      }
      glMeshes.push({ vao, buffers: bufs, subs, visible: m.active });
    }

    // Auto-frame camera from bounds
    const bmin = sc.bounds_min || [-0.5, 0, -0.5];
    const bmax = sc.bounds_max || [0.5, 1.6, 0.5];
    const cx = (bmin[0] + bmax[0]) * 0.5;
    const cy = (bmin[1] + bmax[1]) * 0.5;
    const cz = (bmin[2] + bmax[2]) * 0.5;
    const radius = Math.max(0.008, Math.hypot(bmax[0]-bmin[0], bmax[1]-bmin[1], bmax[2]-bmin[2]) * 0.55);
    cam.tx = cx; cam.ty = cy; cam.tz = cz;
    cam.dist = radius * 2.4;
    cam.baseDist = cam.dist; cam.baseTy = cy; cam.baseTx = cx; cam.baseTz = cz;
    cam.yaw = 0.25; cam.pitch = 0.12;
  }

  function resizeCanvas() {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.floor(canvas.clientWidth * dpr);
    const h = Math.floor(canvas.clientHeight * dpr);
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w; canvas.height = h;
    }
  }

  function renderLoop() {
    resizeCanvas();
    if (autoSpin) cam.yaw += 0.008;
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.clearColor(0.055, 0.071, 0.106, 1.0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);

    const aspect = canvas.width / Math.max(1, canvas.height);
    const nearP = Math.max(0.0005, cam.dist * 0.004);
    const farP = Math.max(200.0, cam.dist * 40.0);
    const proj = mat4Perspective(42 * Math.PI / 180, aspect, nearP, farP);
    const cp = Math.cos(cam.pitch), sp = Math.sin(cam.pitch);
    const ex = cam.tx + cam.dist * cp * Math.sin(cam.yaw);
    const ey = cam.ty + cam.dist * sp;
    const ez = cam.tz + cam.dist * cp * Math.cos(cam.yaw);
    const view = mat4LookAt(ex, ey, ez, cam.tx, cam.ty, cam.tz);
    const mvp = mat4Mul(proj, view);

    if (showGrid) {
      gl.useProgram(gridProg);
      gl.uniformMatrix4fv(gl.getUniformLocation(gridProg, "uMvp"), false, mvp);
      gl.uniform4f(gl.getUniformLocation(gridProg, "uCol"), 0.25, 0.35, 0.52, 0.45);
      gl.bindVertexArray(gridVao);
      gl.drawArrays(gl.LINES, 0, gridVerts.length / 3);
    }

    if (glMeshes.length) {
      // Pass 0: Unity-style Orange Selection Outline (back-face extruded hull)
      if (selectedMeshSet.size > 0) {
        gl.useProgram(outlineProg);
        gl.uniformMatrix4fv(gl.getUniformLocation(outlineProg, "uMvp"), false, mvp);
        gl.uniform1f(gl.getUniformLocation(outlineProg, "uWidth"), Math.max(0.0018, cam.dist * 0.0036));
        gl.enable(gl.CULL_FACE);
        gl.cullFace(gl.FRONT);
        gl.disable(gl.BLEND);
        gl.depthMask(true);
        for (const idx of selectedMeshSet) {
          const m = glMeshes[idx];
          if (!m || !m.visible) continue;
          gl.bindVertexArray(m.vao);
          for (const sm of m.subs) {
            gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, sm.eb);
            gl.drawElements(gl.TRIANGLES, sm.count, gl.UNSIGNED_INT, 0);
          }
        }
        gl.disable(gl.CULL_FACE);
      }

      gl.useProgram(meshProg);
      gl.uniformMatrix4fv(gl.getUniformLocation(meshProg, "uMvp"), false, mvp);
      gl.uniformMatrix4fv(gl.getUniformLocation(meshProg, "uView"), false, view);
      gl.uniform3f(gl.getUniformLocation(meshProg, "uCamPos"), ex, ey, ez);
      const uTex = gl.getUniformLocation(meshProg, "uTex");
      const uBumpTex = gl.getUniformLocation(meshProg, "uBumpTex");
      const uMatCapTex = gl.getUniformLocation(meshProg, "uMatCapTex");
      const uEmissionTex = gl.getUniformLocation(meshProg, "uEmissionTex");
      const uAlphaMaskTex = gl.getUniformLocation(meshProg, "uAlphaMaskTex");
      const uHasBump = gl.getUniformLocation(meshProg, "uHasBump");
      const uBumpScale = gl.getUniformLocation(meshProg, "uBumpScale");
      const uHasMatCap = gl.getUniformLocation(meshProg, "uHasMatCap");
      const uMatCapColor = gl.getUniformLocation(meshProg, "uMatCapColor");
      const uMatCapBlend = gl.getUniformLocation(meshProg, "uMatCapBlend");
      const uHasEmission = gl.getUniformLocation(meshProg, "uHasEmission");
      const uEmissionColor = gl.getUniformLocation(meshProg, "uEmissionColor");
      const uHasAlphaMask = gl.getUniformLocation(meshProg, "uHasAlphaMask");
      const uAlphaMaskMode = gl.getUniformLocation(meshProg, "uAlphaMaskMode");
      const uShadowColor = gl.getUniformLocation(meshProg, "uShadowColor");
      const uShadowBorder = gl.getUniformLocation(meshProg, "uShadowBorder");
      const uShadowBlur = gl.getUniformLocation(meshProg, "uShadowBlur");
      const uMetallic = gl.getUniformLocation(meshProg, "uMetallic");
      const uSmoothness = gl.getUniformLocation(meshProg, "uSmoothness");
      const uAlphaCutoff = gl.getUniformLocation(meshProg, "uAlphaCutoff");
      const uCutout = gl.getUniformLocation(meshProg, "uCutout");
      const uTransparent = gl.getUniformLocation(meshProg, "uTransparent");
      const uIsGlass = gl.getUniformLocation(meshProg, "uIsGlass");
      const uCol = gl.getUniformLocation(meshProg, "uColor");
      const uMode = gl.getUniformLocation(meshProg, "uMode");
      const uHi = gl.getUniformLocation(meshProg, "uHighlight");
      gl.uniform1i(uTex, 0);
      gl.uniform1i(uBumpTex, 1);
      gl.uniform1i(uMatCapTex, 2);
      gl.uniform1i(uEmissionTex, 3);
      gl.uniform1i(uAlphaMaskTex, 4);

      const drawPass = (wantTrans) => {
        if (wantTrans) {
          gl.enable(gl.BLEND);
          gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
          gl.depthMask(false);
        } else {
          gl.disable(gl.BLEND);
          gl.depthMask(true);
        }
        for (let i = 0; i < glMeshes.length; i++) {
          const m = glMeshes[i];
          if (!m.visible) continue;
          gl.bindVertexArray(m.vao);
          gl.uniform1f(uHi, selectedMeshSet.has(i) ? 1.0 : 0.0);
          for (const sm of m.subs) {
            if (!!sm.transparent !== wantTrans) continue;
            gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, sm.eb);
            gl.activeTexture(gl.TEXTURE0);
            gl.bindTexture(gl.TEXTURE_2D, (sm.texId && glTextures[sm.texId]) ? glTextures[sm.texId] : whiteTex);
            const hasB = !!(sm.bumpId && glTextures[sm.bumpId]);
            gl.activeTexture(gl.TEXTURE1);
            gl.bindTexture(gl.TEXTURE_2D, hasB ? glTextures[sm.bumpId] : whiteTex);
            const hasMc = !!(sm.matcapId && glTextures[sm.matcapId] && sm.matcapBlend > 0.01);
            gl.activeTexture(gl.TEXTURE2);
            gl.bindTexture(gl.TEXTURE_2D, hasMc ? glTextures[sm.matcapId] : whiteTex);
            const hasEm = !!(sm.emissionId && glTextures[sm.emissionId]);
            gl.activeTexture(gl.TEXTURE3);
            gl.bindTexture(gl.TEXTURE_2D, hasEm ? glTextures[sm.emissionId] : whiteTex);
            const hasAm = !!(sm.alphaMaskId && glTextures[sm.alphaMaskId]);
            gl.activeTexture(gl.TEXTURE4);
            gl.bindTexture(gl.TEXTURE_2D, hasAm ? glTextures[sm.alphaMaskId] : whiteTex);

            gl.uniform1i(uHasBump, hasB ? 1 : 0);
            gl.uniform1f(uBumpScale, sm.bumpScale);
            gl.uniform1i(uHasMatCap, hasMc ? 1 : 0);
            gl.uniform4f(uMatCapColor, sm.matcapColor[0], sm.matcapColor[1], sm.matcapColor[2], sm.matcapColor[3]);
            gl.uniform1f(uMatCapBlend, sm.matcapBlend);
            gl.uniform1i(uHasEmission, hasEm ? 1 : 0);
            gl.uniform3f(uEmissionColor, sm.emissionColor[0], sm.emissionColor[1], sm.emissionColor[2]);
            gl.uniform1i(uHasAlphaMask, hasAm ? 1 : 0);
            gl.uniform1i(uAlphaMaskMode, sm.alphaMaskMode);
            gl.uniform3f(uShadowColor, sm.shadowColor[0], sm.shadowColor[1], sm.shadowColor[2]);
            gl.uniform1f(uShadowBorder, sm.shadowBorder);
            gl.uniform1f(uShadowBlur, sm.shadowBlur);
            gl.uniform1f(uMetallic, sm.metallic);
            gl.uniform1f(uSmoothness, sm.smoothness);
            gl.uniform1f(uAlphaCutoff, sm.alphaCutoff);
            gl.uniform1i(uCutout, sm.cutout ? 1 : 0);
            gl.uniform1i(uTransparent, wantTrans ? 1 : 0);
            gl.uniform1i(uIsGlass, sm.isGlass ? 1 : 0);
            gl.uniform4f(uCol, sm.color[0], sm.color[1], sm.color[2], sm.color[3]);
            const mInt = renderMode === "clay"
              ? 1
              : (renderMode === "pbr" ? 3 : (renderMode === "toon" ? 0 : (sm.shaderKind === "pbr" ? 3 : 0)));
            gl.uniform1i(uMode, mInt);
            gl.drawElements(gl.TRIANGLES, sm.count, gl.UNSIGNED_INT, 0);
            if (showWire) {
              gl.uniform1i(uMode, 2);
              gl.drawElements(gl.LINES, sm.count, gl.UNSIGNED_INT, 0);
            }
          }
        }
      };
      drawPass(false);
      drawPass(true);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }
    requestAnimationFrame(renderLoop);
  }
  requestAnimationFrame(renderLoop);

  // Mouse camera controls
  canvas.addEventListener("contextmenu", e => e.preventDefault());
  canvas.addEventListener("mousedown", e => {
    dragMode = e.button === 0 ? "orbit" : "pan";
    lastX = e.clientX; lastY = e.clientY;
  });
  window.addEventListener("mouseup", () => { dragMode = null; });
  window.addEventListener("mousemove", e => {
    if (!dragMode) return;
    const dx = e.clientX - lastX, dy = e.clientY - lastY;
    lastX = e.clientX; lastY = e.clientY;
    if (dragMode === "orbit") {
      cam.yaw -= dx * 0.007;
      cam.pitch = Math.max(-1.45, Math.min(1.45, cam.pitch + dy * 0.007));
    } else {
      const s = cam.dist * 0.0014;
      const rx = Math.cos(cam.yaw), rz = -Math.sin(cam.yaw);
      cam.tx -= dx * s * rx;
      cam.tz -= dx * s * rz;
      cam.ty += dy * s;
    }
  });
  canvas.addEventListener("wheel", e => {
    e.preventDefault();
    cam.dist = Math.max(0.15, Math.min(50, cam.dist * (e.deltaY > 0 ? 1.12 : 0.89)));
  }, { passive: false });
  canvas.addEventListener("dblclick", resetCamera);

  function resetCamera() {
    cam.yaw = 0.25; cam.pitch = 0.12; cam.dist = cam.baseDist; cam.ty = cam.baseTy; cam.tx = 0; cam.tz = 0;
  }

  // Toolbar buttons
  document.getElementById("btnResetCam").onclick = resetCamera;
  function setRenderMode(mode) {
    renderMode = mode;
    document.getElementById("btnModeAuto").classList.toggle("toggled", mode === "auto");
    document.getElementById("btnModeToon").classList.toggle("toggled", mode === "toon");
    document.getElementById("btnModePbr").classList.toggle("toggled", mode === "pbr");
    document.getElementById("btnModeClay").classList.toggle("toggled", mode === "clay");
  }
  document.getElementById("btnModeAuto").onclick = () => setRenderMode("auto");
  document.getElementById("btnModeToon").onclick = () => setRenderMode("toon");
  document.getElementById("btnModePbr").onclick = () => setRenderMode("pbr");
  document.getElementById("btnModeClay").onclick = () => setRenderMode("clay");
  document.getElementById("btnWire").onclick = function() { showWire = !showWire; this.classList.toggle("toggled", showWire); };
  document.getElementById("btnGrid").onclick = function() { showGrid = !showGrid; this.classList.toggle("toggled", showGrid); };
  document.getElementById("btnSpin").onclick = function() { autoSpin = !autoSpin; this.classList.toggle("toggled", autoSpin); };
  document.getElementById("btnShowAll").onclick = () => {
    glMeshes.forEach(m => { m.visible = true; });
    renderMeshList();
  };

  // VRChat Radial Wheel + FX Evaluator
  let wheelOpen = false;
  let wheelTab = "pie"; // pie | fx
  let bypassHiddenGates = true;
  let wheelMenuMap = new Map();
  let wheelMenuParamSet = new Set();
  let wheelFxDirectParams = [];
  let wheelTexUrlMap = new Map();
  let wheelStack = [];
  let wheelParams = {};
  let wheelLayerStates = [];
  let activeRadialParam = "";

  function setWheelTab(tab) {
    wheelTab = tab;
    document.getElementById("btnWheelTabPie").classList.toggle("toggled", tab === "pie");
    document.getElementById("btnWheelTabFx").classList.toggle("toggled", tab === "fx");
    document.getElementById("wheelSvg").style.display = tab === "pie" ? "block" : "none";
    document.getElementById("fxDirectList").classList.toggle("show", tab === "fx");
    if (tab === "fx") renderFxDirectList();
    else renderWheel();
  }
  document.getElementById("btnWheelTabPie").onclick = () => setWheelTab("pie");
  document.getElementById("btnWheelTabFx").onclick = () => setWheelTab("fx");
  document.getElementById("chkBypassGate").onchange = e => {
    bypassHiddenGates = !!e.target.checked;
    evalFxAndApply();
    renderWheel();
    if (wheelTab === "fx") renderFxDirectList();
    renderMeshList();
  };

  function toggleWheel(force) {
    if (!scene || !scene.wheel) {
      toast("该模型未包含 VRChat 表情轮盘 (VRCExpressionsMenu)", true);
      return;
    }
    wheelOpen = typeof force === "boolean" ? force : !wheelOpen;
    document.getElementById("wheelOverlay").classList.toggle("show", wheelOpen);
    document.getElementById("btnWheel").classList.toggle("toggled", wheelOpen);
    if (wheelOpen) {
      if (wheelTab === "fx") renderFxDirectList();
      else renderWheel();
    }
  }
  document.getElementById("btnWheel").onclick = () => toggleWheel();
  document.getElementById("btnWheelClose").onclick = () => toggleWheel(false);
  document.getElementById("btnWheelReset").onclick = () => {
    if (!scene || !scene.wheel) return;
    initWheelState(scene);
    evalFxAndApply();
    renderWheel();
    if (wheelTab === "fx") renderFxDirectList();
    renderMeshList();
    toast("已重置轮盘参数为默认值");
  };
  document.getElementById("wheelRadialInput").addEventListener("input", e => {
    if (!activeRadialParam) return;
    const v = parseFloat(e.target.value) || 0;
    wheelParams[activeRadialParam] = v;
    document.getElementById("wheelRadialVal").textContent = Math.round(v * 100) + "%";
    evalFxAndApply();
    renderMeshList();
  });
  window.addEventListener("keydown", e => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
      e.preventDefault();
      document.getElementById("btnOpen").click();
      return;
    }
    if (e.key === "Escape" && wheelOpen) {
      toggleWheel(false);
      return;
    }
    if (e.target && (e.target.tagName === "INPUT" || e.target.tagName === "TEXTAREA")) return;
    if (e.key === "r" || e.key === "R") toggleWheel();
    if (e.key === "f" || e.key === "F") document.getElementById("btnResetCam").click();
  });

  function initWheelState(sc) {
    wheelMenuMap = new Map();
    wheelMenuParamSet = new Set();
    wheelFxDirectParams = [];
    wheelTexUrlMap = new Map();
    wheelStack = [];
    wheelParams = {};
    wheelLayerStates = [];
    activeRadialParam = "";
    document.getElementById("wheelRadialBar").classList.remove("show");
    for (const t of (sc.textures || [])) {
      if (t.data_url) wheelTexUrlMap.set(t.id, t.data_url);
    }
    if (!sc.wheel) {
      toggleWheel(false);
      return;
    }
    for (const m of (sc.wheel.menus || [])) {
      wheelMenuMap.set(m.id, m);
      for (const c of (m.controls || [])) {
        if (c.parameter) wheelMenuParamSet.add(c.parameter);
        for (const sp of (c.sub_parameters || [])) if (sp) wheelMenuParamSet.add(sp);
      }
    }
    for (const p of (sc.wheel.params || [])) wheelParams[p.name] = p.default_value;
    if (sc.wheel.root_menu_id && wheelMenuMap.has(sc.wheel.root_menu_id)) {
      wheelStack = [sc.wheel.root_menu_id];
    }
    wheelLayerStates = (sc.wheel.fx_layers || []).map(l => l.default_state || 0);

    // Collect every FX parameter that drives mesh visibility (for Direct FX tab)
    const pVals = new Map();
    const recordCond = (c) => {
      if (!c.param) return;
      if (!pVals.has(c.param)) pVals.set(c.param, new Set([0, 1]));
      if (c.mode === 6 || c.mode === 7) pVals.get(c.param).add(Math.round(c.threshold));
    };
    for (const l of (sc.wheel.fx_layers || [])) {
      const drivesMesh = (l.states || []).some(s => (s.active_writes && s.active_writes.length) || (s.blend_writes && s.blend_writes.length));
      if (!drivesMesh) continue;
      for (const tr of (l.any_transitions || [])) for (const c of tr.conds) recordCond(c);
      for (const st of (l.states || [])) {
        for (const tr of (st.transitions || [])) for (const c of tr.conds) recordCond(c);
        for (const bw of (st.blend_writes || [])) {
          if (bw.param) {
            if (!pVals.has(bw.param)) pVals.set(bw.param, new Set([0, 1]));
            if (bw.threshold != null) pVals.get(bw.param).add(Math.round(bw.threshold));
          }
        }
      }
    }
    // Filter out obvious internal-only gate params that appear on >12 layers with identical IfNot
    const layerUseCount = new Map();
    for (const l of (sc.wheel.fx_layers || [])) {
      const seen = new Set();
      for (const tr of (l.any_transitions || [])) for (const c of tr.conds) seen.add(c.param);
      for (const st of (l.states || [])) for (const tr of (st.transitions || [])) for (const c of tr.conds) seen.add(c.param);
      for (const p of seen) layerUseCount.set(p, (layerUseCount.get(p) || 0) + 1);
    }
    wheelFxDirectParams = Array.from(pVals.entries())
      .filter(([name]) => !(layerUseCount.get(name) > 10 && !wheelMenuParamSet.has(name)))
      .map(([name, set]) => ({ name, vals: Array.from(set).sort((a, b) => a - b).slice(0, 12) }))
      .sort((a, b) => b.vals.length - a.vals.length || a.name.localeCompare(b.name));
    for (const p of wheelFxDirectParams) wheelMenuParamSet.add(p.name);
    const unl = sc.wheel.unlocked_sinks_count || 0;
    document.getElementById("fxDirectCount").textContent =
      (unl > 0 ? (tr("已解锁") + " " + unl + " · ") : "") + wheelFxDirectParams.length + " FX";
  }

  function checkFxCond(c, hasUserParamInTrans) {
    if (bypassHiddenGates && hasUserParamInTrans && !wheelMenuParamSet.has(c.param)) {
      return true;
    }
    const v = wheelParams[c.param] != null ? wheelParams[c.param] : 0;
    if (c.mode === 1) return v >= 0.5;
    if (c.mode === 2) return v < 0.5;
    if (c.mode === 3) return v > c.threshold;
    if (c.mode === 4) return v < c.threshold;
    if (c.mode === 6) return Math.abs(v - c.threshold) < 0.01;
    if (c.mode === 7) return Math.abs(v - c.threshold) >= 0.01;
    return false;
  }

  function matchConds(conds) {
    if (!conds || !conds.length) return true;
    const hasUser = conds.some(c => wheelMenuParamSet.has(c.param));
    return conds.every(c => checkFxCond(c, hasUser));
  }

  function renderFxDirectList() {
    const el = document.getElementById("fxDirectList");
    if (!wheelFxDirectParams.length) {
      el.innerHTML = '<div style="color:var(--muted);padding:10px;text-align:center">未检测到控制网格显隐的 FX 参数。</div>';
      return;
    }
    el.innerHTML = wheelFxDirectParams.map((p, pi) => {
      const cur = wheelParams[p.name] != null ? wheelParams[p.name] : 0;
      const btns = p.vals.map(v => {
        const on = Math.abs(cur - v) < 0.05;
        const lbl = (p.vals.length === 2 && p.vals[0] === 0 && p.vals[1] === 1) ? (v === 1 ? "开" : "关") : String(v);
        return '<button class="fx-val-btn' + (on ? ' on' : '') + '" onclick="window.__fxSet(' + pi + ',' + v + ')">' + lbl + '</button>';
      }).join("");
      return '<div class="fx-param-card"><div class="fx-param-name">' + esc(p.name) + '</div><div class="fx-param-vals">' + btns + '</div></div>';
    }).join("");
  }
  window.__fxSet = (pi, val) => {
    const p = wheelFxDirectParams[pi];
    if (!p) return;
    wheelParams[p.name] = val;
    const changed = evalFxAndApply();
    renderFxDirectList();
    renderMeshList();
    document.getElementById("wheelStatus").textContent = p.name + " = " + val + (changed > 0 ? (" · 已切换 " + changed + " 个网格") : " · 参数已更新");
  };

  function evalFxAndApply() {
    if (!scene || !scene.wheel) return 0;
    const layers = scene.wheel.fx_layers || [];
    const prevVis = glMeshes.map(m => m.visible);
    // Reset to initial active state before re-applying active FX layer writes
    for (let i = 0; i < glMeshes.length; i++) {
      glMeshes[i].visible = scene.meshes[i] ? !!scene.meshes[i].active : true;
    }
    // Two passes so parameter drivers (Set/Add) propagate across layers
    for (let pass = 0; pass < 2; pass++) {
      for (let li = 0; li < layers.length; li++) {
        const layer = layers[li];
        let cur = wheelLayerStates[li] != null ? wheelLayerStates[li] : (layer.default_state || 0);
        for (let step = 0; step < 8; step++) {
          let next = -1;
          for (const tr of (layer.any_transitions || [])) {
            if (tr.dest !== cur && tr.conds.length > 0 && matchConds(tr.conds)) { next = tr.dest; break; }
          }
          if (next < 0 && layer.states[cur]) {
            for (const tr of (layer.states[cur].transitions || [])) {
              if (tr.conds.length === 0 || matchConds(tr.conds)) {
                if (tr.dest !== cur) { next = tr.dest; break; }
              }
            }
          }
          if (next < 0 || next === cur) break;
          cur = next;
        }
        wheelLayerStates[li] = cur;
        const st = layer.states[cur];
        if (!st) continue;
        if (pass === 0 && st.driver_ops && st.driver_ops.length) {
          for (const op of st.driver_ops) {
            if (op.op_type === 0) wheelParams[op.dest] = op.value;
            else if (op.op_type === 1) wheelParams[op.dest] = (wheelParams[op.dest] || 0) + op.value;
          }
        }
        if (pass === 1) {
          if (st.active_writes) {
            for (const [mi, vis] of st.active_writes) {
              if (glMeshes[mi]) glMeshes[mi].visible = vis;
            }
          }
          if (st.blend_writes && st.blend_writes.length) {
            // Group 1D blend_writes by param or apply Direct BlendTree weights
            const byParam = new Map();
            for (const bw of st.blend_writes) {
              if (!byParam.has(bw.param)) byParam.set(bw.param, []);
              byParam.get(bw.param).push(bw);
            }
            for (const [pname, list] of byParam.entries()) {
              const pv = wheelParams[pname] != null ? wheelParams[pname] : 0;
              if (list.length === 1 && list[0].threshold == null) {
                // Direct BlendTree child weighted by param
                if (pv >= 0.5) {
                  for (const [mi, vis] of list[0].writes) {
                    if (glMeshes[mi]) glMeshes[mi].visible = vis;
                  }
                }
              } else {
                // 1D BlendTree: pick closest threshold child
                let best = list[0], bestDist = 1e9;
                for (const item of list) {
                  const th = item.threshold != null ? item.threshold : 0;
                  const d = Math.abs(pv - th);
                  if (d < bestDist) { bestDist = d; best = item; }
                }
                if (best) {
                  for (const [mi, vis] of best.writes) {
                    if (glMeshes[mi]) glMeshes[mi].visible = vis;
                  }
                }
              }
            }
          }
        }
      }
    }
    let changed = 0;
    for (let i = 0; i < glMeshes.length; i++) {
      if (glMeshes[i].visible !== prevVis[i]) changed++;
    }
    return changed;
  }

  document.getElementById("wheelSvg").addEventListener("click", e => {
    const g = e.target && e.target.closest ? e.target.closest("[data-wheel-act]") : null;
    if (!g) return;
    const act = g.getAttribute("data-wheel-act");
    if (act === "back") window.__wheelBack();
    else if (act === "slice") window.__wheelClick(parseInt(g.getAttribute("data-idx"), 10));
  });

  function renderWheel() {
    const svg = document.getElementById("wheelSvg");
    if (!scene || !scene.wheel || !wheelStack.length) {
      svg.innerHTML = "";
      return;
    }
    const curId = wheelStack[wheelStack.length - 1];
    const menu = wheelMenuMap.get(curId);
    if (!menu) return;

    const crumbs = wheelStack.map(id => (wheelMenuMap.get(id) || {}).name || tr("菜单"));
    document.getElementById("wheelCrumb").textContent = crumbs.join(" / ");

    const ctrls = (menu.controls || []).slice(0, 8);
    const n = Math.max(ctrls.length, 1);
    const R = 136, rIn = 46;
    const step = (Math.PI * 2) / n;
    let out = '<defs><radialGradient id="wg" cx="50%" cy="50%" r="50%"><stop offset="0%" stop-color="#17253d"/><stop offset="100%" stop-color="#0b1220"/></radialGradient></defs>';
    out += '<circle cx="0" cy="0" r="142" fill="url(#wg)" stroke="rgba(56,189,248,0.28)" stroke-width="1.5"/>';

    for (let i = 0; i < ctrls.length; i++) {
      const c = ctrls[i];
      const a0 = -Math.PI / 2 + i * step - step / 2;
      const a1 = a0 + step;
      const am = (a0 + a1) / 2;
      const large = step > Math.PI ? 1 : 0;
      const x0 = Math.cos(a0) * R, y0 = Math.sin(a0) * R;
      const x1 = Math.cos(a1) * R, y1 = Math.sin(a1) * R;
      const xi0 = Math.cos(a0) * rIn, yi0 = Math.sin(a0) * rIn;
      const xi1 = Math.cos(a1) * rIn, yi1 = Math.sin(a1) * rIn;

      const isSub = c.control_type === 103 && c.submenu_id && wheelMenuMap.has(c.submenu_id);
      const isRadial = c.control_type === 203;
      const curVal = c.parameter ? (wheelParams[c.parameter] != null ? wheelParams[c.parameter] : 0) : 0;
      const isOn = !isSub && !isRadial && c.parameter && Math.abs(curVal - c.value) < 0.05;

      const fill = isOn
        ? "rgba(6,182,212,0.45)"
        : (isSub ? "rgba(59,130,246,0.22)" : "rgba(30,41,59,0.62)");
      const stroke = isOn ? "#22d3ee" : "rgba(148,163,184,0.28)";

      const d = n === 1
        ? `M 0 ${-R} A ${R} ${R} 0 1 1 0 ${R} A ${R} ${R} 0 1 1 0 ${-R} M 0 ${-rIn} A ${rIn} ${rIn} 0 1 0 0 ${rIn} A ${rIn} ${rIn} 0 1 0 0 ${-rIn} Z`
        : `M ${xi0.toFixed(1)} ${yi0.toFixed(1)} L ${x0.toFixed(1)} ${y0.toFixed(1)} A ${R} ${R} 0 ${large} 1 ${x1.toFixed(1)} ${y1.toFixed(1)} L ${xi1.toFixed(1)} ${yi1.toFixed(1)} A ${rIn} ${rIn} 0 ${large} 0 ${xi0.toFixed(1)} ${yi0.toFixed(1)} Z`;

      const midR = (R + rIn) * 0.52;
      const cx = Math.cos(am) * midR;
      const cy = Math.sin(am) * midR;
      const iconUrl = c.icon_id ? wheelTexUrlMap.get(c.icon_id) : "";
      const rawLabel = (c.name || c.parameter || tr("项目")).replace(/<[^>]*>/g, "") + (isSub ? " ›" : "");

      out += `<g class="wheel-slice" data-wheel-act="slice" data-idx="${i}">`;
      out += `<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${isOn ? 2.0 : 1}"/>`;
      if (iconUrl) {
        out += `<image href="${iconUrl}" x="${(cx - 14).toFixed(1)}" y="${(cy - 20).toFixed(1)}" width="28" height="28" preserveAspectRatio="xMidYMid meet" style="pointer-events:none"/>`;
        out += `<text class="wheel-lbl" x="${cx.toFixed(1)}" y="${(cy + 19).toFixed(1)}" fill="${isOn ? '#fff' : '#cbd5e1'}" font-size="9.5" text-anchor="middle" font-weight="${isOn ? '700' : '500'}" style="pointer-events:none">${esc(rawLabel)}</text>`;
      } else {
        out += `<text class="wheel-lbl" x="${cx.toFixed(1)}" y="${(cy + 3).toFixed(1)}" fill="${isOn ? '#fff' : '#cbd5e1'}" font-size="10.5" text-anchor="middle" font-weight="${isOn ? '700' : '500'}" style="pointer-events:none">${esc(rawLabel)}</text>`;
      }
      out += `</g>`;
    }

    // Center hub (Back if nested, Close if root)
    const canBack = wheelStack.length > 1;
    out += `<g class="wheel-slice" data-wheel-act="back">`;
    out += `<circle cx="0" cy="0" r="${rIn - 3}" fill="${canBack ? '#1e293b' : '#0f172a'}" stroke="rgba(56,189,248,0.55)" stroke-width="1.6"/>`;
    out += `<text x="0" y="4" fill="#e2e8f0" font-size="11.5" font-weight="700" text-anchor="middle" style="pointer-events:none">${esc(tr(canBack ? '← 返回' : '关闭'))}</text>`;
    out += `</g>`;
    svg.innerHTML = out;
    const maxW = Math.max(46, (2 * Math.PI * ((R + rIn) * 0.52)) / Math.max(4, n) - 8);
    svg.querySelectorAll("text.wheel-lbl").forEach(el => {
      let s = el.textContent || "";
      while (s.length > 1 && el.getComputedTextLength() > maxW) {
        s = s.slice(0, -1);
        el.textContent = s + "…";
      }
    });
  }

  window.__wheelBack = () => {
    if (wheelStack.length > 1) {
      wheelStack.pop();
      document.getElementById("wheelRadialBar").classList.remove("show");
      renderWheel();
    } else {
      toggleWheel(false);
    }
  };

  window.__wheelClick = idx => {
    if (!scene || !scene.wheel || !wheelStack.length) return;
    const menu = wheelMenuMap.get(wheelStack[wheelStack.length - 1]);
    if (!menu || !menu.controls[idx]) return;
    const c = menu.controls[idx];
    const stEl = document.getElementById("wheelStatus");
    if (c.control_type === 103 && c.submenu_id && wheelMenuMap.has(c.submenu_id)) {
      wheelStack.push(c.submenu_id);
      document.getElementById("wheelRadialBar").classList.remove("show");
      stEl.textContent = "";
      renderWheel();
      return;
    }
    if (c.control_type === 203) {
      const rp = (c.sub_parameters && c.sub_parameters[0]) || c.parameter;
      if (rp) {
        activeRadialParam = rp;
        const cur = wheelParams[rp] != null ? wheelParams[rp] : 0;
        document.getElementById("wheelRadialName").textContent = (c.name || rp).replace(/<[^>]*>/g, "");
        document.getElementById("wheelRadialInput").value = cur;
        document.getElementById("wheelRadialVal").textContent = Math.round(cur * 100) + "%";
        document.getElementById("wheelRadialBar").classList.add("show");
      }
      return;
    }
    if (c.parameter) {
      const cur = wheelParams[c.parameter] != null ? wheelParams[c.parameter] : 0;
      const isOn = Math.abs(cur - c.value) < 0.05;
      const nextV = isOn ? (Math.abs(c.value) < 0.05 ? 1 : 0) : c.value;
      wheelParams[c.parameter] = nextV;
      const changed = evalFxAndApply();
      renderWheel();
      renderMeshList();
      stEl.textContent = c.parameter + " = " + nextV + (changed > 0 ? (" · 已切换 " + changed + " 个网格") : " · 参数已更新");
    } else {
      stEl.textContent = (c.name || "Item").replace(/<[^>]*>/g, "") + " (无绑定参数)";
    }
  };

  // Load VRCA
  let lastAttemptedPath = "";
  async function pickAndLoad() {
    const r = await ipcCall("pick_vrca");
    if (r && r.path) loadVrca(r.path);
  }
  document.getElementById("btnOpen").onclick = pickAndLoad;
  document.getElementById("btnEmptyOpen").onclick = () => {
    if (lastAttemptedPath && document.getElementById("vpEmpty").classList.contains("is-error")) {
      loadVrca(lastAttemptedPath);
    } else {
      pickAndLoad();
    }
  };

  async function loadVrca(path) {
    lastAttemptedPath = path;
    const emptyEl = document.getElementById("vpEmpty");
    const emptyTitle = document.getElementById("vpEmptyTitle");
    const emptyMsg = document.getElementById("vpEmptyMsg");
    const emptyBtn = document.getElementById("btnEmptyOpen");
    const pill = document.getElementById("filePill");
    document.getElementById("vpLoading").classList.add("show");
    pill.textContent = path;
    pill.title = path;
    try {
      scene = await ipcCall("load_vrca", { path });
      selectedNodeId = "";
      selectedMeshSet = new Set();
      buildHierarchyData(scene);
      initWheelState(scene);
      emptyEl.classList.remove("is-error");
      emptyEl.style.display = "none";
      uploadSceneToGpu(scene);
      renderMeshList();
      renderInspector();
      toast(tr("载入完成：") + scene.avatar_name + " (" + scene.elapsed_ms + " ms)");
    } catch (e) {
      emptyEl.classList.add("is-error");
      emptyEl.style.display = "flex";
      emptyTitle.textContent = tr("模型解析失败");
      emptyMsg.textContent = e.message || String(e);
      emptyBtn.textContent = tr("重试");
      toast(e.message, true);
    } finally {
      document.getElementById("vpLoading").classList.remove("show");
    }
  }

  function buildHierarchyData(sc) {
    const nodes = sc.nodes || [];
    const byId = new Map();
    const childrenMap = new Map();
    const roots = [];
    for (const n of nodes) {
      byId.set(n.id, n);
      childrenMap.set(n.id, []);
    }
    for (const n of nodes) {
      if (n.parent_id && byId.has(n.parent_id)) {
        childrenMap.get(n.parent_id).push(n.id);
      } else {
        roots.push(n.id);
      }
    }
    const subtreeMeshes = new Map();
    const subtreeTris = new Map();
    function dfs(id) {
      const n = byId.get(id);
      const list = (n.mesh_indices || []).slice();
      for (const cid of (childrenMap.get(id) || [])) {
        const sub = dfs(cid);
        for (const mi of sub) list.push(mi);
      }
      subtreeMeshes.set(id, list);
      let tris = 0;
      for (const mi of list) {
        if (sc.meshes[mi]) tris += sc.meshes[mi].triangle_count || 0;
      }
      subtreeTris.set(id, tris);
      return list;
    }
    for (const rid of roots) dfs(rid);

    expandedNodes = new Set();
    for (const n of nodes) {
      if (n.depth <= 1 && (childrenMap.get(n.id) || []).length > 0) {
        expandedNodes.add(n.id);
      }
    }
    hierData = { byId, childrenMap, roots, subtreeMeshes, subtreeTris };
  }

  document.getElementById("btnHierAll").onclick = () => {
    hierMode = "all";
    document.getElementById("btnHierAll").classList.add("toggled");
    document.getElementById("btnHierMesh").classList.remove("toggled");
    renderMeshList();
  };
  document.getElementById("btnHierMesh").onclick = () => {
    hierMode = "mesh";
    document.getElementById("btnHierMesh").classList.add("toggled");
    document.getElementById("btnHierAll").classList.remove("toggled");
    renderMeshList();
  };
  document.getElementById("btnHierFold").onclick = () => {
    if (!hierData) return;
    if (expandedNodes.size > 1) {
      expandedNodes = new Set();
      for (const rid of hierData.roots) expandedNodes.add(rid);
      document.getElementById("btnHierFold").textContent = "展开";
    } else {
      expandedNodes = new Set();
      for (const [id, kids] of hierData.childrenMap.entries()) {
        if (kids.length > 0) expandedNodes.add(id);
      }
      document.getElementById("btnHierFold").textContent = "折叠";
    }
    renderMeshList();
  };

  document.getElementById("meshSearch").addEventListener("input", renderMeshList);
  function renderMeshList() {
    const el = document.getElementById("meshList");
    if (!scene || !hierData || !(scene.nodes || []).length) {
      el.innerHTML = '<div style="color:var(--muted);padding:12px">尚未载入模型。</div>';
      document.getElementById("meshCount").textContent = "0";
      return;
    }
    const q = document.getElementById("meshSearch").value.trim().toLowerCase();
    document.getElementById("meshCount").textContent = scene.nodes.length + " / " + scene.meshes.length;

    const matchSet = q ? new Set() : null;
    if (q) {
      for (const n of scene.nodes) {
        const hitName = (n.name || "").toLowerCase().includes(q);
        const hitMesh = (n.mesh_indices || []).some(mi => {
          const m = scene.meshes[mi];
          return m && ((m.name || "").toLowerCase().includes(q) || (m.mesh_name || "").toLowerCase().includes(q));
        });
        if (hitName || hitMesh) {
          let cur = n;
          while (cur) {
            matchSet.add(cur.id);
            cur = cur.parent_id ? hierData.byId.get(cur.parent_id) : null;
          }
        }
      }
    }

    const EYE_ON = '<svg class="vis-ico on" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M1.5 8s2.5-4.5 6.5-4.5S14.5 8 14.5 8s-2.5 4.5-6.5 4.5S1.5 8 1.5 8z"/><circle cx="8" cy="8" r="2" fill="currentColor"/></svg>';
    const EYE_OFF = '<svg class="vis-ico off" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M2 2l12 12M6.3 6.3a2 2 0 002.8 2.8M3.3 4.8C2.1 6 1.5 8 1.5 8s2.5 4.5 6.5 4.5c1.3 0 2.4-.4 3.4-1M12.7 11.2C13.9 10 14.5 8 14.5 8s-2.5-4.5-6.5-4.5c-.7 0-1.4.1-2 .3"/></svg>';
    const CUBE_BLUE = '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="#60a5fa" stroke-width="1.4"><path d="M8 1.5L14 4.8v6.4L8 14.5 2 11.2V4.8L8 1.5z"/><path d="M2 4.8L8 8l6-3.2M8 8v6.5"/></svg>';
    const CUBE_GREY = '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="#7c8798" stroke-width="1.3"><path d="M8 1.8L13.6 5v6L8 14.2 2.4 11V5L8 1.8z"/></svg>';

    const rows = [];
    function emit(id, depth) {
      const n = hierData.byId.get(id);
      if (!n) return;
      const subMeshes = hierData.subtreeMeshes.get(id) || [];
      if (hierMode === "mesh" && subMeshes.length === 0) return;
      if (matchSet && !matchSet.has(id)) return;

      const allKids = hierData.childrenMap.get(id) || [];
      const visKids = allKids.filter(cid => {
        if (hierMode === "mesh" && (hierData.subtreeMeshes.get(cid) || []).length === 0) return false;
        if (matchSet && !matchSet.has(cid)) return false;
        return true;
      });
      const hasKids = visKids.length > 0;
      const isExp = q ? true : expandedNodes.has(id);
      const hasOwnMesh = (n.mesh_indices || []).length > 0;
      const hasAnyMesh = subMeshes.length > 0;
      const anyVis = hasAnyMesh ? subMeshes.some(mi => glMeshes[mi] && glMeshes[mi].visible) : n.active;

      const cls = "mesh-row" + (id === selectedNodeId ? " sel" : "") + (anyVis && n.active ? "" : " off");
      const gutter = hasAnyMesh
        ? '<span class="vis-gutter" title="' + (anyVis ? '点击隐藏' : '点击显示') + '" onclick="event.stopPropagation();window.__togNode(\'' + esc(id) + '\')">' + (anyVis ? EYE_ON : EYE_OFF) + '</span>'
        : '<span class="vis-gutter"></span>';
      let guides = '';
      const dClamped = Math.min(depth, 8);
      for (let g = 0; g < dClamped; g++) guides += '<span class="tree-guide"></span>';
      const arrow = hasKids
        ? '<span class="tree-arrow" onclick="event.stopPropagation();window.__togExp(\'' + esc(id) + '\')">' + (isExp ? '▼' : '▶') + '</span>'
        : '<span class="tree-arrow"></span>';
      const ico = '<span class="tree-ico">' + (hasOwnMesh ? CUBE_BLUE : CUBE_GREY) + '</span>';

      rows.push(
        '<div class="' + cls + '" onclick="window.__selNode(\'' + esc(id) + '\')">' +
        gutter + '<span class="tree-indent">' + guides + '</span>' + arrow + ico +
        '<span class="mesh-name" title="' + esc(n.name) + '">' + esc(n.name) + '</span>' +
        '</div>'
      );

      if (hasKids && isExp) {
        for (const cid of visKids) emit(cid, depth + 1);
      }
    }
    for (const rid of hierData.roots) emit(rid, 0);
    el.innerHTML = rows.length ? rows.join("") : '<div style="color:var(--muted);padding:12px">无匹配节点。</div>';

    // Update Unity-style Inspector footer for selected node
    const ft = document.getElementById("hierFooter");
    if (selectedNodeId && hierData.byId.has(selectedNodeId)) {
      const sn = hierData.byId.get(selectedNodeId);
      const sm = hierData.subtreeMeshes.get(selectedNodeId) || [];
      const tris = hierData.subtreeTris.get(selectedNodeId) || 0;
      const vis = sm.length ? sm.some(mi => glMeshes[mi] && glMeshes[mi].visible) : sn.active;
      ft.innerHTML = (sm.length
        ? '<input type="checkbox" ' + (vis ? 'checked ' : '') + 'onchange="window.__togNode(\'' + esc(selectedNodeId) + '\')" />'
        : '') +
        '<span style="color:#e2e8f0;font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1">' + esc(sn.name) + '</span>' +
        (tris > 0 ? '<span style="font-family:Consolas,monospace">' + tris.toLocaleString() + ' tris</span>' : '');
    } else {
      ft.textContent = "未选中物体";
    }
  }

  window.__togExp = id => {
    if (expandedNodes.has(id)) expandedNodes.delete(id);
    else expandedNodes.add(id);
    renderMeshList();
  };
  window.__selNode = id => {
    if (selectedNodeId === id) {
      selectedNodeId = "";
      selectedMeshSet = new Set();
    } else {
      selectedNodeId = id;
      const list = (hierData && hierData.subtreeMeshes.get(id)) || [];
      selectedMeshSet = new Set(list);
    }
    renderMeshList();
  };
  window.__togNode = id => {
    if (!hierData) return;
    const list = hierData.subtreeMeshes.get(id) || [];
    if (!list.length) return;
    const anyVis = list.some(mi => glMeshes[mi] && glMeshes[mi].visible);
    const nextVis = !anyVis;
    for (const mi of list) {
      if (glMeshes[mi]) glMeshes[mi].visible = nextVis;
    }
    renderMeshList();
  };

  function renderInspector() {
    const s = scene.stats;
    const rankCls = "rank-" + s.pc_rank.replace(/\s+/g, "");
    document.getElementById("tab-stats").innerHTML =
      '<div class="rank-row">' +
      '<div><div style="color:var(--muted);font-size:11px">VRChat PC 性能估算评级</div>' +
      '<div style="color:var(--muted);font-size:11px;margin-top:2px">' + esc(scene.unity_version) + ' · ' + scene.elapsed_ms + ' ms</div></div>' +
      '<div class="rank-val ' + rankCls + '">' + esc(s.pc_rank) + '</div>' +
      '</div>' +
      '<div class="stat-grid">' +
      '<div class="stat-box"><div class="stat-k">三角面数</div><div class="stat-v">' + s.triangles.toLocaleString() + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">顶点数</div><div class="stat-v">' + s.vertices.toLocaleString() + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">蒙皮网格</div><div class="stat-v">' + s.skinned_meshes + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">静态网格</div><div class="stat-v">' + s.static_meshes + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">材质槽 / 材质</div><div class="stat-v">' + s.material_slots + ' / ' + s.unique_materials + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">贴图数 / 显存</div><div class="stat-v">' + s.unique_textures + ' / ' + s.texture_vram_mb + 'M</div></div>' +
      '<div class="stat-box"><div class="stat-k">骨骼 / 节点</div><div class="stat-v">' + s.bones + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">变形键</div><div class="stat-v">' + s.blendshapes + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">压缩包大小</div><div class="stat-v">' + fmtBytes(scene.file_size) + '</div></div>' +
      '<div class="stat-box"><div class="stat-k">解压后大小</div><div class="stat-v">' + fmtBytes(scene.uncompressed_size) + '</div></div>' +
      '</div>';

    const texEl = document.getElementById("tab-textures");
    if (!scene.textures.length) {
      texEl.innerHTML = '<div style="color:var(--muted);padding:12px">暂无贴图。</div>';
    } else {
      texEl.innerHTML =
        '<div class="tex-bar"><span style="color:var(--muted);font-size:11.5px">' + scene.textures.length + '</span>' +
        '<button id="btnExpAllTex" style="padding:4px 9px;font-size:11.5px">全部导出 PNG</button></div>' +
        '<div class="tex-grid">' + scene.textures.map(t =>
        '<div class="tex-card">' +
        (t.data_url ? '<img src="' + t.data_url + '" alt="" />' : '<div style="aspect-ratio:1/1;background:var(--bg)"></div>') +
        '<div class="tex-meta">' +
        '<div class="tex-name" title="' + esc(t.name) + '">' + esc(t.name || t.id) + '</div>' +
        '<div class="tex-sub">' + t.width + '×' + t.height + ' · ' + esc(t.format) + '</div>' +
        '<button style="width:100%;margin-top:5px;padding:3px 6px;font-size:11px" onclick="window.__expTex(\'' + esc(t.id) + '\',\'' + esc(t.name || 'tex') + '\')">导出 PNG</button>' +
        '</div></div>'
      ).join("") + '</div>';
      const btnAll = document.getElementById("btnExpAllTex");
      if (btnAll) btnAll.onclick = window.__expAllTex;
    }

    const matEl = document.getElementById("tab-materials");
    matEl.innerHTML = scene.materials.length ? scene.materials.map(m => {
      const rgb = "rgb(" + Math.round(m.color[0]*255) + "," + Math.round(m.color[1]*255) + "," + Math.round(m.color[2]*255) + ")";
      return '<div class="mat-row"><div class="swatch" style="background:' + rgb + '"></div><div style="min-width:0;flex:1">' +
        '<div class="tex-name">' + esc(m.name) + '</div>' +
        '<div class="tex-sub">' + esc(m.main_tex_name || "(无主贴图)") + '</div></div></div>';
    }).join("") : '<div style="color:var(--muted);padding:12px">暂无材质。</div>';

    const bsEl = document.getElementById("tab-shapes");
    bsEl.innerHTML = scene.blendshapes.length ? scene.blendshapes.map(g =>
      '<div class="bs-group"><div class="bs-title">' + esc(g.mesh_name) + ' (' + g.shapes.length + ')</div>' +
      g.shapes.map(s => '<span class="bs-pill">' + esc(s) + '</span>').join("") + '</div>'
    ).join("") : '<div style="color:var(--muted);padding:12px">暂无 BlendShapes。</div>';
  }

  window.__expTex = async (id, name) => {
    try {
      const r = await ipcCall("export_texture", { id, name });
      if (r && !r.cancelled) toast(tr("已导出 PNG") + " (" + r.width + "×" + r.height + ")");
    } catch (e) { toast(e.message, true); }
  };
  window.__expAllTex = async () => {
    if (!scene || !scene.textures || !scene.textures.length) return;
    try {
      const items = scene.textures.map(t => ({ id: String(t.id), name: t.name || String(t.id) }));
      const r = await ipcCall("export_all_textures", { items });
      if (r && !r.cancelled) {
        toast(tr("已导出贴图：") + r.exported + (r.failed ? (" / " + tr("失败") + " " + r.failed) : ""));
      }
    } catch (e) { toast(e.message, true); }
  };

  // 4-Language Live Switcher (ZH / EN / JA / KO)
  const DICT = {
    "打开 .vrca": { en: "Open .vrca", ja: ".vrca を開く", ko: ".vrca 열기" },
    "松开鼠标载入 .vrca 模型文件": { en: "Drop .vrca avatar file here", ja: ".vrca ファイルをドロップして読込", ko: ".vrca 파일을 여기에 놓으세요" },
    "仅支持 .vrca 模型文件": { en: "Only .vrca files are supported", ja: ".vrca ファイルのみ対応しています", ko: ".vrca 파일만 지원합니다" },
    "拖入 .vrca 文件，或点击「打开 .vrca」": {
      en: "Drop a .vrca file, or click Open .vrca",
      ja: ".vrca をドロップ、または「.vrca を開く」をクリック",
      ko: ".vrca 파일을 드롭하거나 「.vrca 열기」를 클릭하세요"
    },
    "拖入 .vrca 文件开始预览": {
      en: "Drop a .vrca file to preview",
      ja: ".vrca をドロップしてプレビュー開始",
      ko: ".vrca 파일을 드롭해 미리보기 시작"
    },
    "模型解析失败": { en: "Failed to parse avatar", ja: "モデルの解析に失敗しました", ko: "모델 파싱 실패" },
    "重试": { en: "Retry", ja: "再試行", ko: "다시 시도" },
    "未选中物体": { en: "No selection", ja: "未選択", ko: "선택 없음" },
    "场景层级": { en: "Hierarchy", ja: "ヒエラルキー", ko: "계층 구조" },
    "搜索节点 / 网格名称...": { en: "Search hierarchy / meshes...", ja: "ノード・メッシュを検索...", ko: "노드 / 메시 검색..." },
    "全部节点": { en: "All", ja: "すべて", ko: "전체" },
    "仅含网格": { en: "Meshes", ja: "メッシュ", ko: "메시만" },
    "折叠": { en: "Fold", ja: "折畳", ko: "접기" },
    "展开": { en: "Expand", ja: "展開", ko: "펼치기" },
    "无匹配节点。": { en: "No matching nodes.", ja: "一致するノードがありません。", ko: "일치하는 노드가 없습니다." },
    "尚未载入模型。": { en: "No avatar loaded.", ja: "モデル未読込。", ko: "로드된 아바타 없음." },
    "重置视角": { en: "Reset Cam", ja: "視点リセット", ko: "시점 초기화" },
    "自动材质": { en: "Auto Mat", ja: "自動材質", ko: "자동 재질" },
    "强制二次元": { en: "Force Toon", ja: "トゥーン固定", ko: "툰 고정" },
    "强制 PBR": { en: "Force PBR", ja: "PBR固定", ko: "PBR 고정" },
    "轮盘": { en: "Wheel", ja: "ホイール", ko: "휠" },
    "直控": { en: "Direct FX", ja: "FX直控", ko: "FX 직접" },
    "预览直通（忽略锁/隐藏门禁）": { en: "Preview Bypass (ignore lock gates)", ja: "プレビュー直通（ロック無視）", ko: "미리보기 직통 (잠금 무시)" },
    "白模": { en: "Clay", ja: "クレイ", ko: "클레이" },
    "线框": { en: "Wireframe", ja: "ワイヤー", ko: "와이어프레임" },
    "网格地面": { en: "Grid", ja: "グリッド", ko: "그리드" },
    "自动旋转": { en: "Auto Spin", ja: "自動回転", ko: "자동 회전" },
    "全部显示": { en: "Show All", ja: "全表示", ko: "모두 표시" },
    "轮盘操控 (R)": { en: "Wheel (R)", ja: "ホイール (R)", ko: "휠 조작 (R)" },
    "重置": { en: "Reset", ja: "リセット", ko: "초기화" },
    "← 返回": { en: "← Back", ja: "← 戻る", ko: "← 뒤로" },
    "关闭": { en: "Close", ja: "閉じる", ko: "닫기" },
    "菜单": { en: "Menu", ja: "メニュー", ko: "메뉴" },
    "项目": { en: "Item", ja: "項目", ko: "항목" },
    "已解锁": { en: "Unlocked", ja: "解除済", ko: "잠금해제" },
    "开": { en: "On", ja: "オン", ko: "켜짐" },
    "关": { en: "Off", ja: "オフ", ko: "꺼짐" },
    "未检测到控制网格显隐的 FX 参数。": { en: "No mesh-toggling FX parameters detected.", ja: "メッシュ表示切替用の FX パラメータがありません。", ko: "메시 표시를 제어하는 FX 파라미터가 없습니다." },
    "该模型未包含 VRChat 表情轮盘 (VRCExpressionsMenu)": { en: "No VRChat Expression Menu found in this avatar.", ja: "VRChat 表情メニューが含まれていません。", ko: "이 아바타에는 VRChat 표정 메뉴가 없습니다." },
    "已重置轮盘参数为默认值": { en: "Wheel parameters reset to defaults", ja: "ホイールパラメータを初期化しました", ko: "휠 파라미터를 기본값으로 초기화했습니다" },
    "载入完成：": { en: "Loaded: ", ja: "読込完了: ", ko: "로드 완료: " },
    "已导出 PNG": { en: "Exported PNG", ja: "PNG 保存完了", ko: "PNG 내보내기 완료" },
    "已导出贴图：": { en: "Exported textures: ", ja: "書出テクスチャ数: ", ko: "내보낸 텍스처: " },
    "失败": { en: "failed", ja: "失敗", ko: "실패" },
    "(无主贴图)": { en: "(No main texture)", ja: "(メインテクスチャなし)", ko: "(메인 텍스처 없음)" },
    "正在解析 UnityFS 网格与贴图...": { en: "Parsing UnityFS meshes & textures...", ja: "UnityFS メッシュとテクスチャを解析中...", ko: "UnityFS 메시 및 텍스처 분석 중..." },
    "体检": { en: "Stats", ja: "診断", ko: "진단" },
    "贴图": { en: "Textures", ja: "テクスチャ", ko: "텍스처" },
    "材质": { en: "Materials", ja: "マテリアル", ko: "머티리얼" },
    "变形键": { en: "BlendShapes", ja: "シェイプキー", ko: "블렌드쉐입" },
    "载入 .vrca 后显示 VRChat 性能评级与统计。": { en: "Load a .vrca to view VRChat PC performance stats.", ja: ".vrca を開くと VRChat 性能統計を表示します。", ko: ".vrca를 열면 VRChat 성능 통계를 표시합니다." },
    "暂无贴图。": { en: "No textures.", ja: "テクスチャなし。", ko: "텍스처 없음." },
    "暂无材质。": { en: "No materials.", ja: "マテリアルなし。", ko: "머티리얼 없음." },
    "暂无 BlendShapes。": { en: "No BlendShapes.", ja: "BlendShapes なし。", ko: "BlendShapes 없음." },
    "VRChat PC 性能估算评级": { en: "Estimated VRChat PC Rank", ja: "VRChat PC 推定ランク", ko: "VRChat PC 예상 등급" },
    "三角面数": { en: "Triangles", ja: "ポリゴン数", ko: "삼각형 수" },
    "顶点数": { en: "Vertices", ja: "頂点数", ko: "정점 수" },
    "蒙皮网格": { en: "Skinned Meshes", ja: "スキンメッシュ", ko: "스킨드 메시" },
    "静态网格": { en: "Static Meshes", ja: "静的メッシュ", ko: "정적 메시" },
    "材质槽 / 材质": { en: "Mat Slots / Unique", ja: "スロット / マテリアル", ko: "슬롯 / 머티리얼" },
    "贴图数 / 显存": { en: "Textures / VRAM", ja: "テクスチャ / VRAM", ko: "텍스처 / VRAM" },
    "骨骼 / 节点": { en: "Transforms", ja: "ボーン / ノード", ko: "본 / 노드" },
    "压缩包大小": { en: "Bundle Size", ja: "ファイルサイズ", ko: "번들 크기" },
    "解压后大小": { en: "Uncompressed", ja: "展開後サイズ", ko: "압축 해제 크기" },
    "导出 PNG": { en: "Export PNG", ja: "PNG 保存", ko: "PNG 내보내기" },
    "全部导出 PNG": { en: "Export All PNG", ja: "すべて PNG 保存", ko: "모두 PNG 내보내기" }
  };

  function detectLang() {
    try {
      const s = localStorage.getItem("vrc_tools_lang") || localStorage.getItem("vrca_viewer_lang");
      if (s && ["zh","en","ja","ko"].includes(s)) return s;
    } catch (e) {}
    const n = (navigator.language || "zh").toLowerCase();
    if (n.startsWith("en")) return "en";
    if (n.startsWith("ja")) return "ja";
    if (n.startsWith("ko")) return "ko";
    return "zh";
  }
  let curLang = detectLang(), trBusy = false;
  function tr(raw) {
    if (!raw || curLang === "zh") return raw;
    const t = raw.trim();
    const hit = DICT[t];
    return (hit && hit[curLang]) ? raw.replace(t, hit[curLang]) : raw;
  }
  function applyI18n(root) {
    trBusy = true;
    try {
      const w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, null);
      let node;
      while ((node = w.nextNode())) {
        const p = node.parentElement;
        if (!p || p.tagName === "SCRIPT" || p.tagName === "STYLE" || (p.closest && p.closest("#langBar"))) continue;
        if (node._zh === undefined || (node._trVal !== undefined && node.nodeValue !== node._trVal && node.nodeValue !== node._zh)) {
          node._zh = node.nodeValue;
        }
        const nv = curLang === "zh" ? node._zh : tr(node._zh);
        node._trVal = nv;
        if (node.nodeValue !== nv) node.nodeValue = nv;
      }
      root.querySelectorAll("input[placeholder]").forEach(el => {
        if (el._zhPh === undefined) el._zhPh = el.getAttribute("placeholder") || "";
        const np = curLang === "zh" ? el._zhPh : tr(el._zhPh);
        if (el.getAttribute("placeholder") !== np) el.setAttribute("placeholder", np);
      });
    } finally { trBusy = false; }
  }
  function setLang(l) {
    if (!["zh","en","ja","ko"].includes(l)) return;
    curLang = l;
    try { localStorage.setItem("vrc_tools_lang", l); } catch (e) {}
    document.querySelectorAll("#langBar .lang-btn").forEach(b => b.classList.toggle("active", b.dataset.lang === l));
    document.documentElement.lang = l === "zh" ? "zh-CN" : l;
    applyI18n(document.body);
    if (wheelOpen) renderWheel();
  }
  document.querySelectorAll("#langBar .lang-btn").forEach(b => b.onclick = () => setLang(b.dataset.lang));
  let queued = false;
  new MutationObserver(() => {
    if (trBusy || curLang === "zh" || queued) return;
    queued = true;
    Promise.resolve().then(() => { queued = false; if (!trBusy && curLang !== "zh") applyI18n(document.body); });
  }).observe(document.body, { childList: true, subtree: true, characterData: true });
  setLang(curLang);
})();
</script>
</body>
</html>
"##;
