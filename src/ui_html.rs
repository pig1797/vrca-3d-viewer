pub const INDEX_HTML: &str = r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>VRCA 3D Viewer · 眠川</title>
<style>
:root {
  --bg: #0b0e14;
  --panel: #121722;
  --panel2: #192130;
  --border: #263146;
  --text: #e6edf7;
  --muted: #8a99b5;
  --accent: #3b82f6;
  --cyan: #06b6d4;
  --ok: #22c55e;
  --warn: #eab308;
  --err: #ef4444;
}
* { box-sizing: border-box; }
html, body {
  margin: 0; padding: 0; height: 100%; width: 100%; overflow: hidden;
  background: var(--bg); color: var(--text);
  font-family: "Segoe UI", "Microsoft YaHei UI", sans-serif; font-size: 12.5px;
}
.shell { display: flex; flex-direction: column; height: 100vh; width: 100vw; }
.topbar {
  height: 48px; background: var(--panel); border-bottom: 1px solid var(--border);
  display: flex; align-items: center; justify-content: space-between; padding: 0 14px; gap: 12px;
  flex-shrink: 0;
}
.brand { display: flex; align-items: center; gap: 10px; font-weight: 700; font-size: 14px; }
.brand-dot {
  width: 10px; height: 10px; border-radius: 50%;
  background: linear-gradient(135deg, var(--accent), var(--cyan));
  box-shadow: 0 0 10px rgba(6,182,212,.6);
}
.top-mid { display: flex; align-items: center; gap: 8px; flex: 1; max-width: 620px; }
.file-pill {
  flex: 1; background: var(--bg); border: 1px solid var(--border); border-radius: 7px;
  padding: 5px 10px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  font-family: Consolas, monospace; font-size: 11.5px;
}
.lang-bar { display: flex; gap: 4px; }
.lang-btn {
  background: var(--panel2); color: var(--muted); border: 1px solid var(--border);
  border-radius: 6px; padding: 4px 8px; font-size: 11px; cursor: pointer;
}
.lang-btn:hover { color: #fff; border-color: var(--accent); }
.lang-btn.active { background: rgba(59,130,246,.22); border-color: var(--accent); color: #fff; font-weight: 600; }
button {
  background: var(--panel2); color: var(--text); border: 1px solid var(--border);
  border-radius: 7px; padding: 6px 11px; cursor: pointer; font-size: 12px; white-space: nowrap;
}
button:hover:not(:disabled) { border-color: var(--accent); color: #fff; }
button.primary { background: linear-gradient(135deg, #2563eb, #0891b2); border-color: transparent; color: #fff; font-weight: 600; }
button.toggled { background: rgba(59,130,246,.25); border-color: var(--accent); color: #fff; }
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
  padding: 10px 12px; border-bottom: 1px solid var(--border);
  display: flex; align-items: center; justify-content: space-between; gap: 8px; font-weight: 600;
}
.pane-search { padding: 8px 10px; border-bottom: 1px solid var(--border); }
.pane-search input {
  width: 100%; background: var(--bg); color: var(--text); border: 1px solid var(--border);
  border-radius: 6px; padding: 6px 9px; font-size: 12px; outline: none;
}
.pane-search input:focus { border-color: var(--accent); }
.pane-body { flex: 1; overflow-y: auto; padding: 8px; }

.viewport-wrap {
  position: relative; background: radial-gradient(circle at 50% 35%, #172033 0%, #090c12 100%);
  min-width: 0; min-height: 0; overflow: hidden;
}
#glCanvas { width: 100%; height: 100%; display: block; cursor: grab; }
#glCanvas:active { cursor: grabbing; }
.vp-toolbar {
  position: absolute; top: 12px; left: 12px; display: flex; gap: 6px; flex-wrap: wrap; z-index: 5;
}
.vp-hint {
  position: absolute; bottom: 10px; left: 12px; background: rgba(11,14,20,.78);
  border: 1px solid var(--border); border-radius: 7px; padding: 5px 10px;
  font-size: 11px; color: var(--muted); pointer-events: none;
}
.vp-empty {
  position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center;
  text-align: center; gap: 10px; color: var(--muted); pointer-events: none;
}
.vp-empty h2 { margin: 0; color: var(--text); font-size: 18px; }
.vp-loading {
  position: absolute; inset: 0; display: none; align-items: center; justify-content: center;
  background: rgba(9,12,18,.82); z-index: 20; font-size: 14px; font-weight: 600; color: #fff;
}
.vp-loading.show { display: flex; }

.mesh-row {
  display: flex; align-items: center; gap: 4px;
  padding: 4px 6px; border-radius: 5px; cursor: pointer; margin-bottom: 1px;
  border: 1px solid transparent; user-select: none;
}
.mesh-row:hover { background: var(--panel2); }
.mesh-row.sel { background: rgba(59,130,246,.22); border-color: rgba(59,130,246,.5); }
.mesh-row.off { opacity: .45; }
.tree-arrow {
  width: 14px; height: 16px; display: inline-flex; align-items: center; justify-content: center;
  color: var(--muted); font-size: 10px; flex-shrink: 0; border-radius: 3px;
}
.tree-arrow:hover { background: rgba(255,255,255,.08); color: #fff; }
.tree-ico {
  width: 14px; height: 14px; display: inline-flex; align-items: center; justify-content: center;
  font-size: 10px; flex-shrink: 0;
}
.tree-ico.mesh { color: var(--cyan); }
.tree-ico.group { color: #93c5fd; }
.tree-ico.bone { color: var(--muted); opacity: .65; }
.mesh-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; }
.mesh-tris { font-size: 10px; color: var(--muted); font-family: Consolas, monospace; flex-shrink: 0; }
.eye-btn {
  padding: 1px 5px; font-size: 10.5px; border-radius: 4px; background: var(--bg); flex-shrink: 0;
}
.hier-tools {
  display: flex; align-items: center; gap: 5px; margin-top: 6px;
}
.hier-tools button {
  flex: 1; padding: 3px 6px; font-size: 11px; border-radius: 5px;
}

.tabs { display: grid; grid-template-columns: repeat(4, 1fr); border-bottom: 1px solid var(--border); }
.tab-btn {
  background: transparent; border: none; border-bottom: 2px solid transparent; border-radius: 0;
  padding: 9px 4px; font-size: 11.5px; color: var(--muted); cursor: pointer;
}
.tab-btn.active { color: #fff; border-bottom-color: var(--cyan); font-weight: 600; }
.tab-page { display: none; }
.tab-page.active { display: block; }

.rank-card {
  background: var(--panel2); border: 1px solid var(--border); border-radius: 8px;
  padding: 12px; margin-bottom: 10px; text-align: center;
}
.rank-badge {
  display: inline-block; padding: 4px 14px; border-radius: 999px; font-weight: 700; font-size: 14px;
  margin-top: 6px;
}
.rank-Excellent { background: rgba(34,197,94,.2); color: #4ade80; border: 1px solid rgba(34,197,94,.5); }
.rank-Good { background: rgba(16,185,129,.2); color: #34d399; border: 1px solid rgba(16,185,129,.5); }
.rank-Medium { background: rgba(234,179,8,.2); color: #facc15; border: 1px solid rgba(234,179,8,.5); }
.rank-Poor { background: rgba(249,115,22,.2); color: #fb923c; border: 1px solid rgba(249,115,22,.5); }
.rank-VeryPoor { background: rgba(239,68,68,.2); color: #f87171; border: 1px solid rgba(239,68,68,.5); }

.stat-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.stat-box {
  background: var(--panel2); border: 1px solid var(--border); border-radius: 7px; padding: 8px 10px;
}
.stat-k { font-size: 11px; color: var(--muted); }
.stat-v { font-size: 14px; font-weight: 700; margin-top: 2px; font-family: Consolas, monospace; }

.tex-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.tex-card {
  background: var(--panel2); border: 1px solid var(--border); border-radius: 8px; overflow: hidden;
  display: flex; flex-direction: column;
}
.tex-card img { width: 100%; aspect-ratio: 1 / 1; object-fit: contain; background: #080a0f; display: block; }
.tex-meta { padding: 6px 8px; font-size: 11px; }
.tex-name { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.tex-sub { color: var(--muted); font-size: 10px; margin-top: 2px; font-family: Consolas, monospace; }

.mat-row {
  display: flex; align-items: center; gap: 8px; padding: 7px 8px;
  background: var(--panel2); border: 1px solid var(--border); border-radius: 7px; margin-bottom: 6px;
}
.swatch { width: 18px; height: 18px; border-radius: 4px; border: 1px solid rgba(255,255,255,.3); flex-shrink: 0; }
.bs-group { margin-bottom: 10px; }
.bs-title { font-weight: 600; color: var(--cyan); margin-bottom: 4px; font-size: 12px; }
.bs-pill {
  display: inline-block; background: var(--panel2); border: 1px solid var(--border);
  border-radius: 5px; padding: 2px 7px; margin: 2px; font-size: 11px; font-family: Consolas, monospace;
}
.toast {
  position: fixed; right: 16px; bottom: 16px; background: var(--panel2); border: 1px solid var(--accent);
  color: #fff; padding: 9px 14px; border-radius: 8px; display: none; z-index: 99;
}
.toast.show { display: block; }
.toast.err { border-color: var(--err); }
</style>
</head>
<body>
<div class="shell">
  <header class="topbar">
    <div class="brand">
      <span class="brand-dot"></span>
      <span>VRCA 3D Viewer</span>
    </div>
    <div class="top-mid">
      <button class="primary" id="btnOpen">打开 .vrca</button>
      <div class="file-pill" id="filePill">拖入 .vrca 模型文件到窗口，或点击左侧「打开 .vrca」</div>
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
      <div class="pane-body" id="meshList">
        <div style="color:var(--muted);padding:12px">尚未载入模型。</div>
      </div>
    </aside>

    <main class="viewport-wrap">
      <canvas id="glCanvas"></canvas>
      <div class="vp-toolbar">
        <button id="btnResetCam">重置视角</button>
        <button id="btnModeShade" class="toggled">贴图着色</button>
        <button id="btnModeClay">白模</button>
        <button id="btnWire">线框</button>
        <button id="btnGrid" class="toggled">网格地面</button>
        <button id="btnSpin">自动旋转</button>
        <button id="btnShowAll">全部显示</button>
      </div>
      <div class="vp-empty" id="vpEmpty">
        <h2>拖入 .vrca 文件立即 3D 预览</h2>
        <div>纯 Rust 离线解析 · WebGL2 实时渲染 · VRChat 性能评级与贴图导出</div>
      </div>
      <div class="vp-loading" id="vpLoading">正在解析 UnityFS 网格与贴图...</div>
      <div class="vp-hint">左键旋转 · 右键/中键平移 · 滚轮缩放 · 双击重置</div>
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
    if (ev === "file_dropped" && data && data.path) loadVrca(data.path);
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
  const gl = canvas.getContext("webgl2", { antialias: true, alpha: true });
  let scene = null;
  let glMeshes = [];
  let glTextures = {};
  let whiteTex = null;
  let selectedNodeId = "";
  let selectedMeshSet = new Set();
  let hierMode = "all"; // all | mesh
  let expandedNodes = new Set();
  let hierData = null;
  let renderMode = "shade"; // shade | clay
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
    out vec3 vNorm;
    out vec2 vUv;
    out vec3 vWorldPos;
    void main() {
      vWorldPos = aPos;
      vNorm = normalize(aNorm);
      vUv = aUv;
      gl_Position = uMvp * vec4(aPos, 1.0);
    }`, `#version 300 es
    precision highp float;
    in vec3 vNorm;
    in vec2 vUv;
    in vec3 vWorldPos;
    uniform sampler2D uTex;
    uniform vec4 uColor;
    uniform int uMode;
    uniform vec3 uCamPos;
    uniform float uHighlight;
    out vec4 fragColor;
    void main() {
      vec3 n = normalize(vNorm);
      if (!gl_FrontFacing) n = -n;
      vec3 v = normalize(uCamPos - vWorldPos);
      vec3 l1 = normalize(vec3(0.55, 0.85, 0.65));
      vec3 l2 = normalize(vec3(-0.6, 0.3, -0.5));
      float d1 = max(dot(n, l1), 0.0);
      float d2 = max(dot(n, l2), 0.0) * 0.35;
      float hemi = 0.55 + 0.45 * n.y;
      float rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.28;
      vec4 baseCol = vec4(0.84, 0.87, 0.92, 1.0);
      if (uMode == 0) {
        vec4 tex = texture(uTex, vUv);
        if (tex.a < 0.08) discard;
        baseCol = tex * uColor;
      } else if (uMode == 2) {
        fragColor = vec4(0.22, 0.78, 1.0, 0.85);
        return;
      }
      vec3 lit = baseCol.rgb * (0.64 * hemi + 0.44 * d1 + 0.18 * d2) + vec3(0.45, 0.65, 1.0) * rim;
      if (uHighlight > 0.5) lit = mix(lit, vec3(0.25, 0.75, 1.0), 0.35);
      fragColor = vec4(lit, 1.0);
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
        subs.push({ eb, count: idx.length, color: sm.color || [1,1,1,1], texId: sm.texture_id });
      }
      glMeshes.push({ vao, buffers: bufs, subs, visible: m.active });
    }

    // Auto-frame camera from bounds
    const bmin = sc.bounds_min || [-0.5, 0, -0.5];
    const bmax = sc.bounds_max || [0.5, 1.6, 0.5];
    const cx = (bmin[0] + bmax[0]) * 0.5;
    const cy = (bmin[1] + bmax[1]) * 0.5;
    const cz = (bmin[2] + bmax[2]) * 0.5;
    const radius = Math.max(0.25, Math.hypot(bmax[0]-bmin[0], bmax[1]-bmin[1], bmax[2]-bmin[2]) * 0.55);
    cam.tx = cx; cam.ty = cy; cam.tz = cz;
    cam.dist = radius * 2.4;
    cam.baseDist = cam.dist; cam.baseTy = cy;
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
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);

    const aspect = canvas.width / Math.max(1, canvas.height);
    const proj = mat4Perspective(42 * Math.PI / 180, aspect, 0.02, 200.0);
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
      gl.useProgram(meshProg);
      gl.uniformMatrix4fv(gl.getUniformLocation(meshProg, "uMvp"), false, mvp);
      gl.uniform3f(gl.getUniformLocation(meshProg, "uCamPos"), ex, ey, ez);
      const uTex = gl.getUniformLocation(meshProg, "uTex");
      const uCol = gl.getUniformLocation(meshProg, "uColor");
      const uMode = gl.getUniformLocation(meshProg, "uMode");
      const uHi = gl.getUniformLocation(meshProg, "uHighlight");
      gl.activeTexture(gl.TEXTURE0);
      gl.uniform1i(uTex, 0);

      for (let i = 0; i < glMeshes.length; i++) {
        const m = glMeshes[i];
        if (!m.visible) continue;
        gl.bindVertexArray(m.vao);
        gl.uniform1f(uHi, selectedMeshSet.has(i) ? 1.0 : 0.0);
        for (const sm of m.subs) {
          gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, sm.eb);
          gl.bindTexture(gl.TEXTURE_2D, (sm.texId && glTextures[sm.texId]) ? glTextures[sm.texId] : whiteTex);
          gl.uniform4f(uCol, sm.color[0], sm.color[1], sm.color[2], sm.color[3]);
          gl.uniform1i(uMode, renderMode === "clay" ? 1 : 0);
          gl.drawElements(gl.TRIANGLES, sm.count, gl.UNSIGNED_INT, 0);
          if (showWire) {
            gl.uniform1i(uMode, 2);
            gl.drawElements(gl.LINES, sm.count, gl.UNSIGNED_INT, 0);
          }
        }
      }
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
  document.getElementById("btnModeShade").onclick = () => {
    renderMode = "shade";
    document.getElementById("btnModeShade").classList.add("toggled");
    document.getElementById("btnModeClay").classList.remove("toggled");
  };
  document.getElementById("btnModeClay").onclick = () => {
    renderMode = "clay";
    document.getElementById("btnModeClay").classList.add("toggled");
    document.getElementById("btnModeShade").classList.remove("toggled");
  };
  document.getElementById("btnWire").onclick = function() { showWire = !showWire; this.classList.toggle("toggled", showWire); };
  document.getElementById("btnGrid").onclick = function() { showGrid = !showGrid; this.classList.toggle("toggled", showGrid); };
  document.getElementById("btnSpin").onclick = function() { autoSpin = !autoSpin; this.classList.toggle("toggled", autoSpin); };
  document.getElementById("btnShowAll").onclick = () => {
    glMeshes.forEach(m => { m.visible = true; });
    renderMeshList();
  };

  // Load VRCA
  document.getElementById("btnOpen").onclick = async () => {
    const r = await ipcCall("pick_vrca");
    if (r && r.path) loadVrca(r.path);
  };

  async function loadVrca(path) {
    document.getElementById("vpLoading").classList.add("show");
    document.getElementById("filePill").textContent = path;
    try {
      scene = await ipcCall("load_vrca", { path });
      selectedNodeId = "";
      selectedMeshSet = new Set();
      buildHierarchyData(scene);
      document.getElementById("vpEmpty").style.display = "none";
      uploadSceneToGpu(scene);
      renderMeshList();
      renderInspector();
      toast("载入完成：" + scene.avatar_name + " (" + scene.elapsed_ms + " ms)");
    } catch (e) {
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

      const pad = Math.min(depth, 18) * 14 + 4;
      const cls = "mesh-row" + (id === selectedNodeId ? " sel" : "") + (anyVis && n.active ? "" : " off");
      const arrow = hasKids
        ? '<span class="tree-arrow" onclick="event.stopPropagation();window.__togExp(\'' + esc(id) + '\')">' + (isExp ? '▾' : '▸') + '</span>'
        : '<span class="tree-arrow"></span>';
      const ico = hasOwnMesh
        ? '<span class="tree-ico mesh" title="Mesh">◆</span>'
        : (hasAnyMesh ? '<span class="tree-ico group" title="GameObject">▸</span>' : '<span class="tree-ico bone" title="Transform">·</span>');
      const tris = hasOwnMesh ? (n.mesh_indices.reduce((a, mi) => a + (scene.meshes[mi] ? scene.meshes[mi].triangle_count : 0), 0)) : 0;
      const trisHtml = tris > 0 ? '<span class="mesh-tris">' + tris.toLocaleString() + '</span>' : '';
      const eyeHtml = hasAnyMesh
        ? '<button class="eye-btn" onclick="event.stopPropagation();window.__togNode(\'' + esc(id) + '\')">' + (anyVis ? '显' : '隐') + '</button>'
        : '';

      rows.push(
        '<div class="' + cls + '" style="padding-left:' + pad + 'px" onclick="window.__selNode(\'' + esc(id) + '\')">' +
        arrow + ico +
        '<span class="mesh-name" title="' + esc(n.name) + '">' + esc(n.name) + '</span>' +
        trisHtml + eyeHtml +
        '</div>'
      );

      if (hasKids && isExp) {
        for (const cid of visKids) emit(cid, depth + 1);
      }
    }
    for (const rid of hierData.roots) emit(rid, 0);
    el.innerHTML = rows.length ? rows.join("") : '<div style="color:var(--muted);padding:12px">无匹配节点。</div>';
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
      '<div class="rank-card">' +
      '<div style="color:var(--muted);font-size:11px">VRChat PC 性能估算评级</div>' +
      '<div class="rank-badge ' + rankCls + '">' + esc(s.pc_rank) + '</div>' +
      '<div style="color:var(--muted);font-size:11px;margin-top:6px">' + esc(scene.unity_version) + ' · ' + scene.elapsed_ms + ' ms</div>' +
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
      texEl.innerHTML = '<div style="color:var(--muted);padding:12px">未检测到贴图。</div>';
    } else {
      texEl.innerHTML = '<div class="tex-grid">' + scene.textures.map(t =>
        '<div class="tex-card">' +
        (t.data_url ? '<img src="' + t.data_url + '" alt="" />' : '<div style="aspect-ratio:1/1;background:#080a0f"></div>') +
        '<div class="tex-meta">' +
        '<div class="tex-name" title="' + esc(t.name) + '">' + esc(t.name || t.id) + '</div>' +
        '<div class="tex-sub">' + t.width + '×' + t.height + ' · ' + esc(t.format) + '</div>' +
        '<button style="width:100%;margin-top:5px;padding:3px 6px;font-size:11px" onclick="window.__expTex(\'' + esc(t.id) + '\',\'' + esc(t.name || 'tex') + '\')">导出 PNG</button>' +
        '</div></div>'
      ).join("") + '</div>';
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
      if (r && !r.cancelled) toast("已导出 PNG (" + r.width + "×" + r.height + ")");
    } catch (e) { toast(e.message, true); }
  };

  // 4-Language Live Switcher (ZH / EN / JA / KO)
  const DICT = {
    "打开 .vrca": { en: "Open .vrca", ja: ".vrca を開く", ko: ".vrca 열기" },
    "拖入 .vrca 模型文件到窗口，或点击左侧「打开 .vrca」": {
      en: "Drop a .vrca file here, or click Open .vrca",
      ja: ".vrca をドロップ、または「.vrca を開く」をクリック",
      ko: ".vrca 파일을 드롭하거나 「.vrca 열기」를 클릭하세요"
    },
    "场景层级": { en: "Hierarchy", ja: "ヒエラルキー", ko: "계층 구조" },
    "搜索节点 / 网格名称...": { en: "Search hierarchy / meshes...", ja: "ノード・メッシュを検索...", ko: "노드 / 메시 검색..." },
    "全部节点": { en: "All", ja: "すべて", ko: "전체" },
    "仅含网格": { en: "Meshes", ja: "メッシュ", ko: "메시만" },
    "折叠": { en: "Fold", ja: "折畳", ko: "접기" },
    "展开": { en: "Expand", ja: "展開", ko: "펼치기" },
    "无匹配节点。": { en: "No matching nodes.", ja: "一致するノードがありません。", ko: "일치하는 노드가 없습니다." },
    "尚未载入模型。": { en: "No avatar loaded.", ja: "モデル未読込。", ko: "로드된 아바타 없음." },
    "重置视角": { en: "Reset Cam", ja: "視点リセット", ko: "시점 초기화" },
    "贴图着色": { en: "Textured", ja: "テクスチャ", ko: "텍스처" },
    "白模": { en: "Clay", ja: "クレイ", ko: "클레이" },
    "线框": { en: "Wireframe", ja: "ワイヤー", ko: "와이어프레임" },
    "网格地面": { en: "Grid", ja: "グリッド", ko: "그리드" },
    "自动旋转": { en: "Auto Spin", ja: "自動回転", ko: "자동 회전" },
    "全部显示": { en: "Show All", ja: "全表示", ko: "모두 표시" },
    "拖入 .vrca 文件立即 3D 预览": {
      en: "Drop a .vrca File for Instant 3D Preview",
      ja: ".vrca をドロップして即座に 3D プレビュー",
      ko: ".vrca 파일을 드롭해 즉시 3D 미리보기"
    },
    "纯 Rust 离线解析 · WebGL2 实时渲染 · VRChat 性能评级与贴图导出": {
      en: "Pure Rust Offline Parser · WebGL2 Viewport · VRChat Rank & Texture Export",
      ja: "Pure Rust オフライン解析 · WebGL2 描画 · VRChat ランク＆テクスチャ書出",
      ko: "Pure Rust 오프라인 파싱 · WebGL2 렌더링 · VRChat 성능 등급 및 텍스처 내보내기"
    },
    "正在解析 UnityFS 网格与贴图...": { en: "Parsing UnityFS meshes & textures...", ja: "UnityFS メッシュとテクスチャを解析中...", ko: "UnityFS 메시 및 텍스처 분석 중..." },
    "左键旋转 · 右键/中键平移 · 滚轮缩放 · 双击重置": {
      en: "LMB Orbit · RMB/MMB Pan · Wheel Zoom · Double-Click Reset",
      ja: "左ドラッグ回転 · 右/中ドラッグ移動 · ホイール拡大縮小 · ダブルクリックでリセット",
      ko: "좌클릭 회전 · 우/중클릭 이동 · 휠 확대/축소 · 더블클릭 초기화"
    },
    "体检": { en: "Stats", ja: "診断", ko: "진단" },
    "贴图": { en: "Textures", ja: "テクスチャ", ko: "텍스처" },
    "材质": { en: "Materials", ja: "マテリアル", ko: "머티리얼" },
    "变形键": { en: "Shapes", ja: "シェイプ", ko: "블렌드쉐입" },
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
    "变形键": { en: "BlendShapes", ja: "シェイプキー", ko: "블렌드쉐입" },
    "压缩包大小": { en: "Bundle Size", ja: "ファイルサイズ", ko: "번들 크기" },
    "解压后大小": { en: "Uncompressed", ja: "展開後サイズ", ko: "압축 해제 크기" },
    "导出 PNG": { en: "Export PNG", ja: "PNG 保存", ko: "PNG 내보내기" },
    "显": { en: "On", ja: "表", ko: "켜짐" },
    "隐": { en: "Off", ja: "隠", ko: "숨김" }
  };

  function detectLang() {
    try {
      const s = localStorage.getItem("vrca_viewer_lang");
      if (s && ["zh","en","ja","ko"].includes(s)) return s;
    } catch (e) {}
    const n = (navigator.language || "en").toLowerCase();
    if (n.startsWith("zh")) return "zh";
    if (n.startsWith("ja")) return "ja";
    if (n.startsWith("ko")) return "ko";
    return "en";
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
        if (node._zh === undefined) node._zh = node.nodeValue;
        const nv = curLang === "zh" ? node._zh : tr(node._zh);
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
    curLang = l;
    try { localStorage.setItem("vrca_viewer_lang", l); } catch (e) {}
    document.querySelectorAll("#langBar .lang-btn").forEach(b => b.classList.toggle("active", b.dataset.lang === l));
    applyI18n(document.body);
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
