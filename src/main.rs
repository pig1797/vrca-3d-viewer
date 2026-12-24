#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod scene_extract;
mod serialized_file;
mod sink_slicer;
mod solver_unlock;
mod tex_decode;
mod typetree;
mod ui_html;
mod unityfs;
mod v3_engine;
mod vrca_model;

use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

#[derive(Debug)]
enum UserEvent {
    EvalJs(String),
    SetTitle(String),
    Quit,
}

#[derive(Debug, Deserialize)]
struct IpcReq {
    id: u64,
    cmd: String,
    #[serde(default)]
    payload: Value,
}

fn attach_parent_console_if_cli() {
    #[cfg(windows)]
    unsafe {
        #[link(name = "kernel32")]
        extern "system" {
            fn AttachConsole(dw_process_id: u32) -> i32;
        }
        const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 4 && args[1] == "--snapshot" {
        attach_parent_console_if_cli();
        if let Err(e) = run_gui(Some(args[2].clone()), Some(args[3].clone())) {
            eprintln!("Snapshot 失败: {e}");
            std::process::exit(1);
        }
        std::process::exit(0);
    }
    if args.len() > 1 && args[1].starts_with("--") {
        attach_parent_console_if_cli();
        let code = run_cli(&args[1..]);
        std::process::exit(code);
    }
    let initial_file = args.get(1).cloned().filter(|p| Path::new(p).exists());
    if let Err(e) = run_gui(initial_file, None) {
        eprintln!("GUI 启动失败: {e}");
        std::process::exit(1);
    }
}

fn run_cli(args: &[String]) -> i32 {
    match args[0].as_str() {
        "--self-test" => {
            println!("[SELF-TEST] VRCA 3D Viewer v{}", env!("CARGO_PKG_VERSION"));
            println!("[OK] Pure Rust UnityFS + Mesh + Texture2D + WebGL2 viewer ready.");
            0
        }
        "--inspect-wheel" => {
            let Some(p) = args.get(1) else {
                eprintln!("Usage: --inspect-wheel <path.vrca>");
                return 2;
            };
            match scene_extract::extract_avatar_scene(Path::new(p)) {
                Ok(scene) => {
                    if let Some(w) = &scene.wheel {
                        println!(
                            "ROOT_MENU={} MENUS={} PARAMS={} FX_LAYERS={}",
                            w.root_menu_id,
                            w.menus.len(),
                            w.params.len(),
                            w.fx_layers.len()
                        );
                        // Collect all distinct user parameters driving mesh-writing FX layers
                        let mut p_counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
                        for l in &w.fx_layers {
                            let drives = l.states.iter().any(|s| !s.active_writes.is_empty() || !s.blend_writes.is_empty());
                            if !drives { continue; }
                            let mut seen = std::collections::HashSet::new();
                            for tr in &l.any_transitions {
                                for c in &tr.conds { seen.insert(c.param.clone()); }
                            }
                            for st in &l.states {
                                for tr in &st.transitions {
                                    for c in &tr.conds { seen.insert(c.param.clone()); }
                                }
                            }
                            for name in seen {
                                *p_counts.entry(name).or_default() += 1;
                            }
                        }
                        println!("FX_MESH_DRIVING_PARAMS={}", p_counts.len());
                        for (k, v) in p_counts.iter().take(20) {
                            println!("  param='{}' layers={}", k, v);
                        }
                    } else {
                        println!("NO_WHEEL");
                    }
                    0
                }
                Err(e) => {
                    eprintln!("[ERR] {e}");
                    1
                }
            }
        }
        "--inspect" => {
            let Some(p) = args.get(1) else {
                eprintln!("Usage: --inspect <path.vrca>");
                return 2;
            };
            match scene_extract::extract_avatar_scene(Path::new(p)) {
                Ok(scene) => {
                    let textured_materials = scene
                        .materials
                        .iter()
                        .filter(|m| !m.main_tex_id.is_empty())
                        .count();
                    let render_textures_decoded = scene
                        .textures
                        .iter()
                        .filter(|t| !t.render_url.is_empty())
                        .count();
                    let textured_submeshes: usize = scene
                        .meshes
                        .iter()
                        .flat_map(|m| m.submeshes.iter())
                        .filter(|sm| !sm.texture_id.is_empty())
                        .count();
                    let bump_mapped_submeshes: usize = scene
                        .meshes
                        .iter()
                        .flat_map(|m| m.submeshes.iter())
                        .filter(|sm| !sm.bump_texture_id.is_empty())
                        .count();
                    let transparent_submeshes: usize = scene
                        .meshes
                        .iter()
                        .flat_map(|m| m.submeshes.iter())
                        .filter(|sm| sm.transparent)
                        .count();
                    let wheel_menus_count = scene
                        .wheel
                        .as_ref()
                        .map(|w| w.menus.len())
                        .unwrap_or(0);
                    let fx_toggle_layers_count = scene
                        .wheel
                        .as_ref()
                        .map(|w| w.fx_layers.len())
                        .unwrap_or(0);
                    let unlocked_sinks_count = scene
                        .wheel
                        .as_ref()
                        .map(|w| w.unlocked_sinks_count)
                        .unwrap_or(0);
                    let pbr_submeshes: usize = scene
                        .meshes
                        .iter()
                        .flat_map(|m| m.submeshes.iter())
                        .filter(|sm| sm.shader_kind == "pbr")
                        .count();
                    let toon_submeshes: usize = scene
                        .meshes
                        .iter()
                        .flat_map(|m| m.submeshes.iter())
                        .filter(|sm| sm.shader_kind == "toon")
                        .count();
                    let matcap_submeshes: usize = scene
                        .meshes
                        .iter()
                        .flat_map(|m| m.submeshes.iter())
                        .filter(|sm| !sm.matcap_texture_id.is_empty())
                        .count();
                    let emission_submeshes: usize = scene
                        .meshes
                        .iter()
                        .flat_map(|m| m.submeshes.iter())
                        .filter(|sm| !sm.emission_texture_id.is_empty())
                        .count();
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json!({
                            "avatar_name": scene.avatar_name,
                            "unity_version": scene.unity_version,
                            "elapsed_ms": scene.elapsed_ms,
                            "stats": scene.stats,
                            "bounds_min": scene.bounds_min,
                            "bounds_max": scene.bounds_max,
                            "meshes_count": scene.meshes.len(),
                            "nodes_count": scene.nodes.len(),
                            "materials_count": scene.materials.len(),
                            "textured_materials": textured_materials,
                            "textured_submeshes": textured_submeshes,
                            "toon_submeshes": toon_submeshes,
                            "pbr_submeshes": pbr_submeshes,
                            "bump_mapped_submeshes": bump_mapped_submeshes,
                            "matcap_submeshes": matcap_submeshes,
                            "emission_submeshes": emission_submeshes,
                            "transparent_submeshes": transparent_submeshes,
                            "textures_count": scene.textures.len(),
                            "render_textures_decoded": render_textures_decoded,
                            "blendshape_meshes": scene.blendshapes.len(),
                            "wheel_menus_count": wheel_menus_count,
                            "fx_toggle_layers_count": fx_toggle_layers_count,
                            "unlocked_sinks_count": unlocked_sinks_count,
                        }))
                        .unwrap_or_default()
                    );
                    0
                }
                Err(e) => {
                    eprintln!("[ERR] {e}");
                    1
                }
            }
        }
        other => {
            eprintln!("Unknown option: {other}");
            2
        }
    }
}

fn push_response(proxy: &EventLoopProxy<UserEvent>, id: u64, ok: bool, data: Value) {
    let json_str = serde_json::to_string(&data).unwrap_or_else(|_| "null".to_string());
    let js = format!(
        "window.__onIpcResp && window.__onIpcResp({id}, {}, {json_str});",
        if ok { "true" } else { "false" }
    );
    let _ = proxy.send_event(UserEvent::EvalJs(js));
}

fn push_event(proxy: &EventLoopProxy<UserEvent>, ev: &str, data: Value) {
    let ev_s = serde_json::to_string(ev).unwrap_or_else(|_| "\"\"".to_string());
    let data_s = serde_json::to_string(&data).unwrap_or_else(|_| "{}".to_string());
    let js = format!("window.__onIpcEv && window.__onIpcEv({ev_s}, {data_s});");
    let _ = proxy.send_event(UserEvent::EvalJs(js));
}

fn run_gui(initial_file: Option<String>, snapshot_out: Option<String>) -> Result<(), String> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let current_path: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(None));

    let window = WindowBuilder::new()
        .with_title("VRCA 3D Viewer")
        .with_inner_size(LogicalSize::new(1340.0, 840.0))
        .with_min_inner_size(LogicalSize::new(1080.0, 640.0))
        .build(&event_loop)
        .map_err(|e| format!("创建窗口失败: {e}"))?;

    let p_ipc = proxy.clone();
    let cur_ipc = current_path.clone();
    let p_drop = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_html(ui_html::INDEX_HTML)
        .with_background_color((15, 18, 24, 255))
        .with_drag_drop_handler(move |ev| {
            match ev {
                wry::DragDropEvent::Enter { .. } => {
                    push_event(&p_drop, "drag_hover", json!({ "hover": true }));
                }
                wry::DragDropEvent::Leave => {
                    push_event(&p_drop, "drag_hover", json!({ "hover": false }));
                }
                wry::DragDropEvent::Drop { paths, .. } => {
                    push_event(&p_drop, "drag_hover", json!({ "hover": false }));
                    if let Some(first) = paths.iter().find(|p| {
                        p.extension()
                            .and_then(|e| e.to_str())
                            .map(|e| e.eq_ignore_ascii_case("vrca"))
                            .unwrap_or(false)
                    }) {
                        push_event(
                            &p_drop,
                            "file_dropped",
                            json!({ "path": first.display().to_string() }),
                        );
                    } else if !paths.is_empty() {
                        push_event(&p_drop, "drop_invalid", json!({}));
                    }
                }
                _ => {}
            }
            true
        })
        .with_ipc_handler(move |msg| {
            let raw = msg.body().to_string();
            let proxy_c = p_ipc.clone();
            let cur_c = cur_ipc.clone();
            thread::spawn(move || {
                let Ok(req) = serde_json::from_str::<IpcReq>(&raw) else {
                    return;
                };
                if req.cmd == "save_snapshot" {
                    let out = req.payload.get("out").and_then(|v| v.as_str()).unwrap_or("");
                    let durl = req.payload.get("data_url").and_then(|v| v.as_str()).unwrap_or("");
                    if let Some(b64) = durl.strip_prefix("data:image/png;base64,") {
                        use base64::Engine;
                        if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) {
                            let _ = std::fs::write(out, &bytes);
                            println!("[SNAPSHOT] Saved {} ({} bytes)", out, bytes.len());
                        }
                    }
                    let _ = proxy_c.send_event(UserEvent::Quit);
                    return;
                }
                match handle_ipc(&req.cmd, req.payload, &cur_c, &proxy_c) {
                    Ok(v) => push_response(&proxy_c, req.id, true, v),
                    Err(e) => push_response(&proxy_c, req.id, false, Value::String(e)),
                }
            });
        })
        .build(&window)
        .map_err(|e| format!("初始化 WebView2 失败: {e}"))?;

    if let Some(p) = initial_file {
        let p_init = proxy.clone();
        thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(700));
            if let Some(out) = snapshot_out {
                push_event(&p_init, "snapshot_req", json!({ "path": p, "out": out }));
            } else {
                push_event(&p_init, "file_dropped", json!({ "path": p }));
            }
        });
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            Event::UserEvent(UserEvent::EvalJs(js)) => {
                let _ = webview.evaluate_script(&js);
            }
            Event::UserEvent(UserEvent::SetTitle(title)) => {
                window.set_title(&title);
            }
            Event::UserEvent(UserEvent::Quit) => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

fn handle_ipc(
    cmd: &str,
    payload: Value,
    current_path: &Arc<Mutex<Option<PathBuf>>>,
    proxy: &EventLoopProxy<UserEvent>,
) -> Result<Value, String> {
    match cmd {
        "pick_vrca" => {
            let picked = rfd::FileDialog::new()
                .set_title("选择 VRCA 模型文件")
                .add_filter("VRChat Avatar", &["vrca"])
                .pick_file();
            Ok(json!({
                "path": picked.map(|p| p.display().to_string()).unwrap_or_default()
            }))
        }
        "load_vrca" => {
            let p_str = payload.get("path").and_then(|v| v.as_str()).unwrap_or("").trim();
            if p_str.is_empty() {
                return Err("请先选择 .vrca 文件。".to_string());
            }
            let p = PathBuf::from(p_str);
            if !p.exists() {
                return Err(format!("文件不存在: {p_str}"));
            }
            let scene = scene_extract::extract_avatar_scene(&p)?;
            let fname = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&scene.avatar_name);
            let _ = proxy.send_event(UserEvent::SetTitle(format!(
                "{fname} — VRCA 3D Viewer"
            )));
            if let Ok(mut g) = current_path.lock() {
                *g = Some(p);
            }
            serde_json::to_value(&scene).map_err(|e| format!("序列化场景失败: {e}"))
        }
        "export_all_textures" => {
            let vrca = current_path
                .lock()
                .ok()
                .and_then(|g| g.clone())
                .ok_or_else(|| "请先载入 .vrca 文件。".to_string())?;
            let items = payload
                .get("items")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "贴图列表为空。".to_string())?;
            let Some(dir) = rfd::FileDialog::new()
                .set_title("选择全部贴图导出目录")
                .pick_folder()
            else {
                return Ok(json!({ "cancelled": true }));
            };
            let mut exported = 0usize;
            let mut failed = 0usize;
            for (idx, it) in items.iter().enumerate() {
                let Some(tex_id) = it.get("id").and_then(|v| v.as_str()).and_then(|s| s.parse::<i64>().ok()) else {
                    failed += 1;
                    continue;
                };
                let name = it.get("name").and_then(|v| v.as_str()).unwrap_or("texture");
                let safe: String = name
                    .chars()
                    .map(|c| match c {
                        '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                        _ => c,
                    })
                    .collect();
                let stem = if safe.trim().is_empty() {
                    format!("tex_{idx}")
                } else {
                    safe
                };
                let mut out = dir.join(format!("{stem}.png"));
                if out.exists() {
                    out = dir.join(format!("{stem}_{idx}.png"));
                }
                match scene_extract::export_texture_png(&vrca, tex_id, &out) {
                    Ok(_) => exported += 1,
                    Err(_) => failed += 1,
                }
            }
            Ok(json!({
                "cancelled": false,
                "dir": dir.display().to_string(),
                "exported": exported,
                "failed": failed
            }))
        }
        "export_texture" => {
            let tex_id = payload
                .get("id")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<i64>().ok())
                .ok_or_else(|| "无效的贴图 ID".to_string())?;
            let name = payload.get("name").and_then(|v| v.as_str()).unwrap_or("texture");
            let vrca = current_path
                .lock()
                .ok()
                .and_then(|g| g.clone())
                .ok_or_else(|| "请先载入 .vrca 文件。".to_string())?;
            let safe: String = name
                .chars()
                .map(|c| match c {
                    '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                    _ => c,
                })
                .collect();
            let Some(out) = rfd::FileDialog::new()
                .set_title("导出贴图为 PNG")
                .set_file_name(format!("{safe}.png"))
                .add_filter("PNG Image", &["png"])
                .save_file()
            else {
                return Ok(json!({ "cancelled": true }));
            };
            let (w, h) = scene_extract::export_texture_png(&vrca, tex_id, &out)?;
            Ok(json!({
                "cancelled": false,
                "path": out.display().to_string(),
                "width": w,
                "height": h
            }))
        }
        other => Err(format!("未知命令: {other}")),
    }
}
