use crate::serialized_file::SerializedAssetFile;
use crate::tex_decode::{
    decode_unity_texture_to_rgba, downsample_rgba, encode_rgba_png, estimate_vram_bytes,
    texture_format_name,
};
use crate::typetree::TtValue;
use crate::unityfs::UnityFsBundle;
use crate::v3_engine::analyze_v3_as_sinks_and_candidates;
use crate::vrca_model::AvatarBundleModel;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Instant;

const MAX_RENDER_MESHES: usize = 256;
const MAX_PREVIEW_TEXTURES: usize = 160;
const MAX_TEX_DIM: usize = 8192;
const MAX_TEX_BYTES: usize = 64 * 1024 * 1024;
const RENDER_TEX_MAX_DIM: usize = 1024;
const BUMP_TEX_MAX_DIM: usize = 512;
const GALLERY_TEX_MAX_DIM: usize = 192;

#[derive(Debug, Clone, Serialize)]
pub struct AvatarScenePayload {
    pub file_name: String,
    pub file_size: u64,
    pub uncompressed_size: u64,
    pub unity_version: String,
    pub target_platform: i32,
    pub avatar_name: String,
    pub elapsed_ms: u64,
    pub stats: PerformanceStats,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub nodes: Vec<SceneNodeInfo>,
    pub meshes: Vec<RenderMeshPayload>,
    pub materials: Vec<MaterialInfo>,
    pub textures: Vec<TextureInfo>,
    pub blendshapes: Vec<MeshBlendShapes>,
    pub wheel: Option<WheelPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WheelPayload {
    pub root_menu_id: String,
    pub menus: Vec<WheelMenuPayload>,
    pub params: Vec<WheelParamPayload>,
    pub fx_layers: Vec<FxLayerPayload>,
    pub unlocked_sinks_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct WheelMenuPayload {
    pub id: String,
    pub name: String,
    pub controls: Vec<WheelControlPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WheelControlPayload {
    pub name: String,
    pub control_type: i32,
    pub parameter: String,
    pub value: f32,
    pub sub_parameters: Vec<String>,
    pub submenu_id: String,
    pub icon_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WheelParamPayload {
    pub name: String,
    pub value_type: i32,
    pub default_value: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct FxLayerPayload {
    pub name: String,
    pub default_state: usize,
    pub states: Vec<FxStatePayload>,
    pub any_transitions: Vec<FxTransPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FxStatePayload {
    pub active_writes: Vec<(usize, bool)>,
    pub transitions: Vec<FxTransPayload>,
    pub driver_ops: Vec<FxDriverOpPayload>,
    pub blend_writes: Vec<FxBlendWritePayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FxDriverOpPayload {
    pub dest: String,
    pub op_type: i32,
    pub value: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct FxBlendWritePayload {
    pub param: String,
    pub threshold: Option<f32>,
    pub writes: Vec<(usize, bool)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FxTransPayload {
    pub dest: usize,
    pub conds: Vec<FxCondPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FxCondPayload {
    pub param: String,
    pub mode: i32,
    pub threshold: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PerformanceStats {
    pub pc_rank: String,
    pub triangles: u64,
    pub vertices: u64,
    pub skinned_meshes: usize,
    pub static_meshes: usize,
    pub material_slots: usize,
    pub unique_materials: usize,
    pub unique_textures: usize,
    pub texture_vram_mb: f64,
    pub bones: usize,
    pub blendshapes: usize,
    pub total_objects: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SceneNodeInfo {
    pub id: String,
    pub parent_id: String,
    pub name: String,
    pub active: bool,
    pub depth: usize,
    pub mesh_indices: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RenderMeshPayload {
    pub id: String,
    pub go_id: String,
    pub name: String,
    pub mesh_name: String,
    pub kind: String,
    pub active: bool,
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub positions_b64: String,
    pub normals_b64: String,
    pub uvs_b64: String,
    pub submeshes: Vec<SubMeshPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubMeshPayload {
    pub indices_b64: String,
    pub index_count: usize,
    pub material_id: String,
    pub shader_kind: String, // "toon" | "pbr"
    pub color: [f32; 4],
    pub texture_id: String,
    pub bump_texture_id: String,
    pub bump_scale: f32,
    pub matcap_texture_id: String,
    pub matcap_color: [f32; 4],
    pub matcap_blend: f32,
    pub emission_texture_id: String,
    pub emission_color: [f32; 3],
    pub alpha_mask_id: String,
    pub alpha_mask_mode: i32,
    pub shadow_color: [f32; 3],
    pub shadow_border: f32,
    pub shadow_blur: f32,
    pub metallic: f32,
    pub smoothness: f32,
    pub alpha_cutoff: f32,
    pub cutout: bool,
    pub transparent: bool,
    pub is_glass: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MaterialInfo {
    pub id: String,
    pub name: String,
    pub color: [f32; 4],
    pub main_tex_id: String,
    pub main_tex_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TextureInfo {
    pub id: String,
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub format: String,
    pub vram_bytes: u64,
    pub data_url: String,
    pub render_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MeshBlendShapes {
    pub mesh_name: String,
    pub shapes: Vec<String>,
}

#[derive(Clone)]
struct TransformData {
    go_id: i64,
    parent_tf_id: i64,
    children_tf_ids: Vec<i64>,
    pos: [f32; 3],
    rot: [f32; 4],
    scale: [f32; 3],
}

#[derive(Clone)]
struct PendingMesh {
    mesh_id: i64,
    name: String,
    vertex_count: usize,
    channels: Vec<(u8, u8, u8, u8)>,
    inline_vb: Vec<u8>,
    stream_req_idx: Option<usize>,
    index_format: i32,
    index_bytes: Vec<u8>,
    submeshes: Vec<(usize, usize, i32, i32)>,
    blendshapes: Vec<String>,
    bind_poses: Vec<[f32; 16]>,
    legacy_skin: Vec<([f32; 4], [u32; 4])>,
}

#[derive(Clone)]
struct ParsedMat {
    name: String,
    shader_name: String,
    shader_kind: String, // "toon" | "pbr"
    color: [f32; 4],
    main_tex_id: i64,
    bump_tex_id: i64,
    bump_scale: f32,
    matcap_tex_id: i64,
    matcap_color: [f32; 4],
    matcap_blend: f32,
    emission_tex_id: i64,
    emission_color: [f32; 3],
    alpha_mask_id: i64,
    alpha_mask_mode: i32,
    shadow_color: [f32; 3],
    shadow_border: f32,
    shadow_blur: f32,
    metallic: f32,
    smoothness: f32,
    alpha_cutoff: f32,
    cutout: bool,
    transparent: bool,
    is_glass: bool,
}

struct PendingTex {
    path_id: i64,
    name: String,
    width: usize,
    height: usize,
    format: i32,
    has_mips: bool,
    inline_data: Vec<u8>,
    stream_req_idx: Option<usize>,
    used_by_material: bool,
    used_as_bump: bool,
    used_as_icon: bool,
}

struct RendererEntry {
    go_id: i64,
    mesh_id: i64,
    kind: &'static str,
    enabled: bool,
    material_ids: Vec<i64>,
    bone_ids: Vec<i64>,
}

pub fn extract_avatar_scene(path: &Path) -> Result<AvatarScenePayload, String> {
    let t0 = Instant::now();
    let file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("avatar.vrca")
        .to_string();

    let bundle = UnityFsBundle::inspect(path)?;
    let uncompressed_size: u64 = bundle.blocks.iter().map(|b| b.uncompressed_size as u64).sum();
    let nodes = bundle.extract_serialized_nodes(path)?;
    let primary_node = nodes
        .into_iter()
        .find(|n| !n.node.name.ends_with(".resS") && !n.node.name.ends_with(".resource"))
        .ok_or_else(|| "未在包内找到有效的 Unity SerializedFile。".to_string())?;

    let asset = SerializedAssetFile::parse(
        primary_node.node.index,
        primary_node.node.name.clone(),
        primary_node.bytes,
    )?;

    let total_objects = asset.objects.len();
    let unity_version = if !asset.unity_version.is_empty() {
        asset.unity_version.clone()
    } else {
        bundle.version_engine.clone()
    };
    let target_platform = asset.target_platform;

    let mut go_names: HashMap<i64, String> = HashMap::new();
    let mut go_active: HashMap<i64, bool> = HashMap::new();
    let mut go_to_tf: HashMap<i64, i64> = HashMap::new();
    let mut transforms: HashMap<i64, TransformData> = HashMap::new();
    let mut mesh_filters: HashMap<i64, i64> = HashMap::new();
    let mut renderers: Vec<RendererEntry> = Vec::new();
    let mut shader_names: HashMap<i64, String> = HashMap::new();
    let mut raw_materials: Vec<(i64, String, i64, TtValue)> = Vec::new();
    let mut mat_map: HashMap<i64, ParsedMat> = HashMap::new();
    let mut pending_meshes: HashMap<i64, PendingMesh> = HashMap::new();
    let mut pending_textures: Vec<PendingTex> = Vec::new();
    let mut stream_reqs: Vec<(String, u64, usize)> = Vec::new();

    for (&pid, obj) in &asset.objects {
        match obj.class_id {
            1 => {
                if let Ok(t) = asset.read_object(obj) {
                    let name = t.get("m_Name").and_then(|v| v.as_str()).unwrap_or_default();
                    let active = t.get("m_IsActive").and_then(|v| v.as_i64()).unwrap_or(1) != 0;
                    go_names.insert(pid, name);
                    go_active.insert(pid, active);
                }
            }
            4 => {
                if let Ok(t) = asset.read_object(obj) {
                    let go_id = read_pptr_id(t.get("m_GameObject"));
                    let parent_tf_id = read_pptr_id(t.get("m_Father"));
                    let pos = read_vec3(t.get("m_LocalPosition"), [0.0, 0.0, 0.0]);
                    let rot = read_quat(t.get("m_LocalRotation"));
                    let scale = read_vec3(t.get("m_LocalScale"), [1.0, 1.0, 1.0]);
                    let mut children_tf_ids = Vec::new();
                    if let Some(arr) = t.get("m_Children").and_then(unwrap_array) {
                        for c in arr {
                            let cid = read_pptr_id(Some(c));
                            if cid != 0 {
                                children_tf_ids.push(cid);
                            }
                        }
                    }
                    if go_id != 0 {
                        go_to_tf.insert(go_id, pid);
                    }
                    transforms.insert(
                        pid,
                        TransformData {
                            go_id,
                            parent_tf_id,
                            children_tf_ids,
                            pos,
                            rot,
                            scale,
                        },
                    );
                }
            }
            33 => {
                if let Ok(t) = asset.read_object(obj) {
                    let go_id = read_pptr_id(t.get("m_GameObject"));
                    let mesh_id = read_pptr_id(t.get("m_Mesh"));
                    if go_id != 0 && mesh_id != 0 {
                        mesh_filters.insert(go_id, mesh_id);
                    }
                }
            }
            25 => {
                if let Ok(t) = asset.read_object(obj) {
                    let go_id = read_pptr_id(t.get("m_GameObject"));
                    let enabled = t.get("m_Enabled").and_then(|v| v.as_i64()).unwrap_or(1) != 0;
                    let material_ids = read_pptr_list(t.get("m_Materials"));
                    if go_id != 0 {
                        renderers.push(RendererEntry {
                            go_id,
                            mesh_id: 0,
                            kind: "MeshRenderer",
                            enabled,
                            material_ids,
                            bone_ids: Vec::new(),
                        });
                    }
                }
            }
            137 => {
                if let Ok(t) = asset.read_object(obj) {
                    let go_id = read_pptr_id(t.get("m_GameObject"));
                    let mesh_id = read_pptr_id(t.get("m_Mesh"));
                    let enabled = t.get("m_Enabled").and_then(|v| v.as_i64()).unwrap_or(1) != 0;
                    let material_ids = read_pptr_list(t.get("m_Materials"));
                    let bone_ids = read_pptr_list(t.get("m_Bones"));
                    if go_id != 0 && mesh_id != 0 {
                        renderers.push(RendererEntry {
                            go_id,
                            mesh_id,
                            kind: "SkinnedMeshRenderer",
                            enabled,
                            material_ids,
                            bone_ids,
                        });
                    }
                }
            }
            21 => {
                if let Ok(t) = asset.read_object(obj) {
                    let name = t.get("m_Name").and_then(|v| v.as_str()).unwrap_or_default();
                    let shader_id = read_pptr_id(t.get("m_Shader"));
                    raw_materials.push((pid, name, shader_id, t));
                }
            }
            48 => {
                if let Ok(t) = asset.read_object(obj) {
                    let sname = t
                        .get("m_ParsedForm")
                        .and_then(|pf| pf.get("m_Name"))
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .or_else(|| t.get("m_Name").and_then(|v| v.as_str()))
                        .unwrap_or_default();
                    if !sname.is_empty() {
                        shader_names.insert(pid, sname);
                    }
                }
            }
            28 => {
                if let Ok(t) = asset.read_object(obj) {
                    let name = t.get("m_Name").and_then(|v| v.as_str()).unwrap_or_default();
                    let width = t.get("m_Width").and_then(|v| v.as_i64()).unwrap_or(0) as usize;
                    let height = t.get("m_Height").and_then(|v| v.as_i64()).unwrap_or(0) as usize;
                    let format = t.get("m_TextureFormat").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let mip_count = t.get("m_MipCount").and_then(|v| v.as_i64()).unwrap_or(1);
                    if width > 0 && height > 0 && width <= MAX_TEX_DIM && height <= MAX_TEX_DIM {
                        let inline_data = match t.get("image data") {
                            Some(TtValue::Bytes(b)) if !b.is_empty() => b.clone(),
                            _ => Vec::new(),
                        };
                        let mut stream_req_idx = None;
                        if inline_data.is_empty() {
                            if let Some(sd) = t.get("m_StreamData") {
                                let s_off = sd.get("offset").and_then(|v| v.as_u64()).unwrap_or(0);
                                let s_size = sd.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                                let s_path = sd.get("path").and_then(|v| v.as_str()).unwrap_or_default();
                                if s_size > 0 && s_size <= MAX_TEX_BYTES && !s_path.is_empty() {
                                    stream_req_idx = Some(stream_reqs.len());
                                    stream_reqs.push((s_path, s_off, s_size));
                                }
                            }
                        }
                        pending_textures.push(PendingTex {
                            path_id: pid,
                            name,
                            width,
                            height,
                            format,
                            has_mips: mip_count > 1,
                            inline_data,
                            stream_req_idx,
                            used_by_material: false,
                            used_as_bump: false,
                            used_as_icon: false,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    // Parse Materials now that all Shader names (class_id=48) are known
    for (pid, name, shader_id, t) in raw_materials {
        let sname = shader_names.get(&shader_id).map(|s| s.as_str()).unwrap_or("");
        let pm = parse_material_props(&name, sname, &t);
        mat_map.insert(pid, pm);
    }

    // Bind MeshFilter meshes onto MeshRenderers
    for r in &mut renderers {
        if r.mesh_id == 0 {
            if let Some(&mid) = mesh_filters.get(&r.go_id) {
                r.mesh_id = mid;
            }
        }
    }
    renderers.retain(|r| r.mesh_id != 0);

    // Determine which Mesh objects are actually referenced
    let referenced_mesh_ids: HashSet<i64> = renderers.iter().map(|r| r.mesh_id).collect();
    for &mid in &referenced_mesh_ids {
        let Some(obj) = asset.objects.get(&mid) else {
            continue;
        };
        if obj.class_id != 43 {
            continue;
        }
        let Ok(t) = asset.read_object(obj) else {
            continue;
        };
        if let Some(pm) = parse_pending_mesh(mid, &t, &mut stream_reqs) {
            pending_meshes.insert(mid, pm);
        }
    }

    // Extract VRChat Expression Menu, Parameters & FX Animator via vrca_model
    let vrc_model = AvatarBundleModel::extract(&asset).ok();
    let mut icon_tex_ids: HashSet<i64> = HashSet::new();
    if let Some(ref vm) = vrc_model {
        for menu in vm.menus.values() {
            for c in &menu.controls {
                if c.icon_id != 0 {
                    icon_tex_ids.insert(c.icon_id);
                }
            }
        }
    }

    // Mark textures referenced by materials (albedo + normal + matcap + emission + alpha_mask) and radial menu icons
    let used_albedo_ids: HashSet<i64> = mat_map
        .values()
        .map(|m| m.main_tex_id)
        .filter(|&id| id != 0)
        .collect();
    let mut used_aux_ids: HashSet<i64> = HashSet::new();
    for m in mat_map.values() {
        for &id in &[m.bump_tex_id, m.matcap_tex_id, m.emission_tex_id, m.alpha_mask_id] {
            if id != 0 {
                used_aux_ids.insert(id);
            }
        }
    }
    for pt in &mut pending_textures {
        if used_albedo_ids.contains(&pt.path_id) {
            pt.used_by_material = true;
        }
        if used_aux_ids.contains(&pt.path_id) {
            pt.used_as_bump = true;
        }
        if icon_tex_ids.contains(&pt.path_id) {
            pt.used_as_icon = true;
        }
    }

    // Single streaming pass over .resS for ALL meshes + textures
    let streamed_slices = if !stream_reqs.is_empty() {
        bundle
            .extract_node_ranges(path, &stream_reqs)
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    // Compute world matrices and active-in-hierarchy for all Transforms
    let mut world_mats: HashMap<i64, [f32; 16]> = HashMap::new();
    let mut active_in_hier: HashMap<i64, bool> = HashMap::new();
    let tf_ids: Vec<i64> = transforms.keys().copied().collect();
    for tf_id in tf_ids {
        compute_world_transform(
            tf_id,
            &transforms,
            &go_active,
            &mut world_mats,
            &mut active_in_hier,
            0,
        );
    }

    // Decode textures (material albedo & normal maps & menu icons first, then up to MAX_PREVIEW_TEXTURES)
    pending_textures.sort_by(|a, b| {
        let pa = (a.used_by_material as u8) * 4 + (a.used_as_bump as u8) * 2 + (a.used_as_icon as u8);
        let pb = (b.used_by_material as u8) * 4 + (b.used_as_bump as u8) * 2 + (b.used_as_icon as u8);
        pb.cmp(&pa)
            .then_with(|| (b.width * b.height).cmp(&(a.width * a.height)))
    });

    let mut total_vram_bytes: u64 = 0;
    let mut tex_infos: Vec<TextureInfo> = Vec::new();
    let mut tex_names: HashMap<i64, String> = HashMap::new();
    let mut decoded_count = 0usize;

    for pt in &pending_textures {
        let vram = estimate_vram_bytes(pt.width, pt.height, pt.format, pt.has_mips);
        total_vram_bytes = total_vram_bytes.saturating_add(vram);
        tex_names.insert(pt.path_id, pt.name.clone());

        let mut data_url = String::new();
        let mut render_url = String::new();
        if pt.used_by_material || pt.used_as_bump || pt.used_as_icon || decoded_count < MAX_PREVIEW_TEXTURES {
            let raw: &[u8] = if !pt.inline_data.is_empty() {
                &pt.inline_data
            } else if let Some(ri) = pt.stream_req_idx {
                streamed_slices.get(ri).map(|v| v.as_slice()).unwrap_or(&[])
            } else {
                &[]
            };
            if !raw.is_empty() {
                if let Some(rgba) =
                    decode_unity_texture_to_rgba(raw, pt.width, pt.height, pt.format)
                {
                    let (gw, gh, gthumb) =
                        downsample_rgba(&rgba, pt.width, pt.height, GALLERY_TEX_MAX_DIM);
                    if let Some(png_bytes) = encode_rgba_png(&gthumb, gw, gh) {
                        data_url = format!("data:image/png;base64,{}", B64.encode(&png_bytes));
                    }
                    if pt.used_by_material || pt.used_as_bump {
                        let max_d = if pt.used_by_material {
                            RENDER_TEX_MAX_DIM
                        } else {
                            BUMP_TEX_MAX_DIM
                        };
                        let (rw, rh, rtex) = downsample_rgba(&rgba, pt.width, pt.height, max_d);
                        if let Some(png_bytes) = encode_rgba_png(&rtex, rw, rh) {
                            render_url = format!("data:image/png;base64,{}", B64.encode(&png_bytes));
                        }
                    }
                    decoded_count += 1;
                }
            }
        }
        tex_infos.push(TextureInfo {
            id: pt.path_id.to_string(),
            name: pt.name.clone(),
            width: pt.width,
            height: pt.height,
            format: texture_format_name(pt.format).to_string(),
            vram_bytes: vram,
            data_url,
            render_url,
        });
    }

    // Build Material list
    let mut materials: Vec<MaterialInfo> = mat_map
        .iter()
        .map(|(&pid, m)| MaterialInfo {
            id: pid.to_string(),
            name: m.name.clone(),
            color: m.color,
            main_tex_id: if m.main_tex_id != 0 {
                m.main_tex_id.to_string()
            } else {
                String::new()
            },
            main_tex_name: tex_names.get(&m.main_tex_id).cloned().unwrap_or_default(),
        })
        .collect();
    materials.sort_by(|a, b| a.name.cmp(&b.name));

    // Decode meshes & build render payloads
    let mut render_meshes: Vec<RenderMeshPayload> = Vec::new();
    let mut go_to_mesh_indices: HashMap<i64, Vec<usize>> = HashMap::new();
    let mut total_tris: u64 = 0;
    let mut total_verts: u64 = 0;
    let mut skinned_count = 0usize;
    let mut static_count = 0usize;
    let mut material_slots = 0usize;
    let mut all_blendshapes: Vec<MeshBlendShapes> = Vec::new();
    let mut seen_bs_meshes: HashSet<i64> = HashSet::new();

    let mut mesh_bounds: Vec<([f32; 3], [f32; 3])> = Vec::new();
    let mut bmin = [f32::INFINITY; 3];
    let mut bmax = [f32::NEG_INFINITY; 3];

    for (r_idx, r) in renderers.iter().enumerate() {
        if render_meshes.len() >= MAX_RENDER_MESHES {
            break;
        }
        let Some(pm) = pending_meshes.get(&r.mesh_id) else {
            continue;
        };
        if !pm.blendshapes.is_empty() && seen_bs_meshes.insert(pm.mesh_id) {
            all_blendshapes.push(MeshBlendShapes {
                mesh_name: pm.name.clone(),
                shapes: pm.blendshapes.clone(),
            });
        }
        let vb: &[u8] = if !pm.inline_vb.is_empty() {
            &pm.inline_vb
        } else if let Some(ri) = pm.stream_req_idx {
            streamed_slices.get(ri).map(|v| v.as_slice()).unwrap_or(&[])
        } else {
            &[]
        };
        if vb.is_empty() || pm.vertex_count == 0 {
            continue;
        }

        let tf_id = go_to_tf.get(&r.go_id).copied().unwrap_or(0);
        let is_active = r.enabled
            && go_active.get(&r.go_id).copied().unwrap_or(true)
            && active_in_hier.get(&tf_id).copied().unwrap_or(true);
        let world_mat = world_mats.get(&tf_id).copied().unwrap_or_else(mat4_identity);

        let Some((mut positions, mut normals, uvs, sub_indices, skin_data)) =
            decode_mesh_buffers(pm, vb)
        else {
            continue;
        };

        // Precompute skin matrices (boneWorld * bindPose) for SkinnedMeshRenderer
        let n_verts = positions.len() / 3;
        let use_skinning = r.kind == "SkinnedMeshRenderer"
            && !r.bone_ids.is_empty()
            && !pm.bind_poses.is_empty()
            && skin_data.len() == n_verts;
        let skin_mats: Vec<[f32; 16]> = if use_skinning {
            let count = r.bone_ids.len().min(pm.bind_poses.len());
            (0..count)
                .map(|b| {
                    let bw = world_mats
                        .get(&r.bone_ids[b])
                        .copied()
                        .unwrap_or_else(mat4_identity);
                    mat4_mul(&bw, &pm.bind_poses[b])
                })
                .collect()
        } else {
            Vec::new()
        };

        // Transform vertices into WebGL right-handed world space (negate X)
        let apply_world = !use_skinning && (r.kind == "MeshRenderer" || !is_identity_mat(&world_mat));
        let has_normals = normals.len() == positions.len();
        let mut mmin = [f32::INFINITY; 3];
        let mut mmax = [f32::NEG_INFINITY; 3];
        for i in 0..n_verts {
            let px = positions[i * 3];
            let py = positions[i * 3 + 1];
            let pz = positions[i * 3 + 2];
            let (wx, wy, wz, wnx, wny, wnz) = if use_skinning {
                let (w4, idx4) = skin_data[i];
                let mut sx = 0.0f32;
                let mut sy = 0.0f32;
                let mut sz = 0.0f32;
                let mut snx = 0.0f32;
                let mut sny = 0.0f32;
                let mut snz = 0.0f32;
                let mut wsum = 0.0f32;
                let (nx, ny, nz) = if has_normals {
                    (normals[i * 3], normals[i * 3 + 1], normals[i * 3 + 2])
                } else {
                    (0.0, 1.0, 0.0)
                };
                for k in 0..4 {
                    let wk = w4[k];
                    let bi = idx4[k] as usize;
                    if wk > 1e-5 && bi < skin_mats.len() {
                        let m = &skin_mats[bi];
                        let (tx, ty, tz) = transform_point(m, px, py, pz);
                        sx += tx * wk;
                        sy += ty * wk;
                        sz += tz * wk;
                        if has_normals {
                            snx += (m[0] * nx + m[4] * ny + m[8] * nz) * wk;
                            sny += (m[1] * nx + m[5] * ny + m[9] * nz) * wk;
                            snz += (m[2] * nx + m[6] * ny + m[10] * nz) * wk;
                        }
                        wsum += wk;
                    }
                }
                if wsum > 1e-4 {
                    let inv = 1.0 / wsum;
                    let nlen = (snx * snx + sny * sny + snz * snz).sqrt();
                    let (fnx, fny, fnz) = if nlen > 1e-6 {
                        (snx / nlen, sny / nlen, snz / nlen)
                    } else {
                        (0.0, 1.0, 0.0)
                    };
                    (sx * inv, sy * inv, sz * inv, fnx, fny, fnz)
                } else {
                    let (tx, ty, tz) = transform_point(&world_mat, px, py, pz);
                    let (tnx, tny, tnz) = if has_normals {
                        transform_normal(&world_mat, nx, ny, nz)
                    } else {
                        (0.0, 1.0, 0.0)
                    };
                    (tx, ty, tz, tnx, tny, tnz)
                }
            } else if apply_world {
                let (tx, ty, tz) = transform_point(&world_mat, px, py, pz);
                let (tnx, tny, tnz) = if has_normals {
                    transform_normal(&world_mat, normals[i * 3], normals[i * 3 + 1], normals[i * 3 + 2])
                } else {
                    (0.0, 1.0, 0.0)
                };
                (tx, ty, tz, tnx, tny, tnz)
            } else {
                let (tnx, tny, tnz) = if has_normals {
                    (normals[i * 3], normals[i * 3 + 1], normals[i * 3 + 2])
                } else {
                    (0.0, 1.0, 0.0)
                };
                (px, py, pz, tnx, tny, tnz)
            };

            // Convert Unity LH -> WebGL RH
            let gx = -wx;
            let gy = wy;
            let gz = wz;
            positions[i * 3] = gx;
            positions[i * 3 + 1] = gy;
            positions[i * 3 + 2] = gz;

            if is_active && gx.is_finite() && gy.is_finite() && gz.is_finite() {
                mmin[0] = mmin[0].min(gx);
                mmin[1] = mmin[1].min(gy);
                mmin[2] = mmin[2].min(gz);
                mmax[0] = mmax[0].max(gx);
                mmax[1] = mmax[1].max(gy);
                mmax[2] = mmax[2].max(gz);
            }

            if has_normals {
                normals[i * 3] = -wnx;
                normals[i * 3 + 1] = wny;
                normals[i * 3 + 2] = wnz;
            }
        }

        if mmin[0].is_finite() {
            mesh_bounds.push((mmin, mmax));
        }

        // Flip triangle winding due to X-negation and compute normals if missing
        let mut submeshes_out = Vec::new();
        let mut mesh_tris = 0usize;
        let mut need_normals = normals.len() != positions.len();
        if need_normals {
            normals = vec![0.0f32; positions.len()];
        }

        for (sm_i, mut idx_vec) in sub_indices.into_iter().enumerate() {
            if idx_vec.len() < 3 {
                continue;
            }
            let tri_n = idx_vec.len() / 3;
            idx_vec.truncate(tri_n * 3);
            for t in 0..tri_n {
                idx_vec.swap(t * 3 + 1, t * 3 + 2);
                if need_normals {
                    let i0 = idx_vec[t * 3] as usize;
                    let i1 = idx_vec[t * 3 + 1] as usize;
                    let i2 = idx_vec[t * 3 + 2] as usize;
                    if i0 < n_verts && i1 < n_verts && i2 < n_verts {
                        let p0 = [positions[i0 * 3], positions[i0 * 3 + 1], positions[i0 * 3 + 2]];
                        let p1 = [positions[i1 * 3], positions[i1 * 3 + 1], positions[i1 * 3 + 2]];
                        let p2 = [positions[i2 * 3], positions[i2 * 3 + 1], positions[i2 * 3 + 2]];
                        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
                        let cn = [
                            e1[1] * e2[2] - e1[2] * e2[1],
                            e1[2] * e2[0] - e1[0] * e2[2],
                            e1[0] * e2[1] - e1[1] * e2[0],
                        ];
                        for &vi in &[i0, i1, i2] {
                            normals[vi * 3] += cn[0];
                            normals[vi * 3 + 1] += cn[1];
                            normals[vi * 3 + 2] += cn[2];
                        }
                    }
                }
            }
            mesh_tris += tri_n;

            let mat_id = r.material_ids.get(sm_i).copied().unwrap_or(0);
            let id_or_empty = |v: i64| if v != 0 { v.to_string() } else { String::new() };
            let pm_opt = mat_map.get(&mat_id);

            let go_name_check = go_names.get(&r.go_id).map(|s| s.as_str()).unwrap_or("");
            let go_low = go_name_check.to_ascii_lowercase();
            let mesh_low = pm.name.to_ascii_lowercase();
            let mat_low = pm_opt.map(|m| m.name.to_ascii_lowercase()).unwrap_or_default();
            let obj_is_glasses = go_low.contains("glass")
                || go_low.contains("lens")
                || go_low.contains("megane")
                || go_name_check.contains("眼镜")
                || go_name_check.contains("镜片")
                || mesh_low.contains("glass")
                || mesh_low.contains("lens")
                || mesh_low.contains("megane")
                || pm.name.contains("眼镜")
                || pm.name.contains("镜片");
            let mat_is_frame = mat_low.contains("frame")
                || mat_low.contains("metal")
                || mat_low.contains("rim")
                || mat_low.contains("gold")
                || mat_low.contains("silver")
                || pm_opt.map(|m| m.name.contains("框") || m.metallic > 0.45).unwrap_or(false);
            let eff_is_glass = pm_opt.map(|m| m.is_glass).unwrap_or(false)
                || (obj_is_glasses && !mat_is_frame && pm_opt.map(|m| m.main_tex_id == 0 || m.transparent || m.color[3] < 0.99 || m.smoothness > 0.3).unwrap_or(true));
            let eff_transparent = pm_opt.map(|m| m.transparent).unwrap_or(false) || eff_is_glass;

            submeshes_out.push(SubMeshPayload {
                indices_b64: B64.encode(u32_slice_as_bytes(&idx_vec)),
                index_count: idx_vec.len(),
                material_id: id_or_empty(mat_id),
                shader_kind: pm_opt
                    .map(|m| m.shader_kind.clone())
                    .unwrap_or_else(|| "toon".to_string()),
                color: pm_opt.map(|m| m.color).unwrap_or([0.86, 0.88, 0.92, 1.0]),
                texture_id: pm_opt.map(|m| id_or_empty(m.main_tex_id)).unwrap_or_default(),
                bump_texture_id: pm_opt.map(|m| id_or_empty(m.bump_tex_id)).unwrap_or_default(),
                bump_scale: pm_opt.map(|m| m.bump_scale).unwrap_or(1.0),
                matcap_texture_id: pm_opt.map(|m| id_or_empty(m.matcap_tex_id)).unwrap_or_default(),
                matcap_color: pm_opt.map(|m| m.matcap_color).unwrap_or([1.0, 1.0, 1.0, 1.0]),
                matcap_blend: pm_opt.map(|m| m.matcap_blend).unwrap_or(0.0),
                emission_texture_id: pm_opt.map(|m| id_or_empty(m.emission_tex_id)).unwrap_or_default(),
                emission_color: pm_opt.map(|m| m.emission_color).unwrap_or([0.0, 0.0, 0.0]),
                alpha_mask_id: pm_opt.map(|m| id_or_empty(m.alpha_mask_id)).unwrap_or_default(),
                alpha_mask_mode: pm_opt.map(|m| m.alpha_mask_mode).unwrap_or(0),
                shadow_color: pm_opt.map(|m| m.shadow_color).unwrap_or([0.78, 0.74, 0.82]),
                shadow_border: pm_opt.map(|m| m.shadow_border).unwrap_or(0.5),
                shadow_blur: pm_opt.map(|m| m.shadow_blur).unwrap_or(0.15),
                metallic: pm_opt.map(|m| m.metallic).unwrap_or(0.0),
                smoothness: pm_opt.map(|m| m.smoothness).unwrap_or(0.35),
                alpha_cutoff: pm_opt.map(|m| m.alpha_cutoff).unwrap_or(0.05),
                cutout: pm_opt.map(|m| m.cutout).unwrap_or(false),
                transparent: eff_transparent,
                is_glass: eff_is_glass,
            });
        }

        if need_normals {
            let mut mmin = [f32::INFINITY; 3];
        let mut mmax = [f32::NEG_INFINITY; 3];
        for i in 0..n_verts {
                let nx = normals[i * 3];
                let ny = normals[i * 3 + 1];
                let nz = normals[i * 3 + 2];
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                if len > 1e-6 {
                    normals[i * 3] = nx / len;
                    normals[i * 3 + 1] = ny / len;
                    normals[i * 3 + 2] = nz / len;
                } else {
                    normals[i * 3 + 1] = 1.0;
                }
            }
            need_normals = false;
        }
        let _ = need_normals;

        if submeshes_out.is_empty() {
            continue;
        }

        if r.kind == "SkinnedMeshRenderer" {
            skinned_count += 1;
        } else {
            static_count += 1;
        }
        material_slots += r.material_ids.len().max(1);
        total_tris += mesh_tris as u64;
        total_verts += n_verts as u64;

        let mesh_idx = render_meshes.len();
        go_to_mesh_indices.entry(r.go_id).or_default().push(mesh_idx);

        let go_name = go_names
            .get(&r.go_id)
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| pm.name.clone());

        render_meshes.push(RenderMeshPayload {
            id: format!("m_{r_idx}"),
            go_id: r.go_id.to_string(),
            name: go_name,
            mesh_name: pm.name.clone(),
            kind: r.kind.to_string(),
            active: is_active,
            vertex_count: n_verts,
            triangle_count: mesh_tris,
            positions_b64: B64.encode(f32_slice_as_bytes(&positions)),
            normals_b64: B64.encode(f32_slice_as_bytes(&normals)),
            uvs_b64: B64.encode(f32_slice_as_bytes(&uvs)),
            submeshes: submeshes_out,
        });
    }

    // Outlier-resistant bounds: ignore >8m skyboxes/world props if normal avatar meshes exist
    let normal_bounds: Vec<&([f32; 3], [f32; 3])> = mesh_bounds
        .iter()
        .filter(|(mn, mx)| {
            let dx = mx[0] - mn[0];
            let dy = mx[1] - mn[1];
            let dz = mx[2] - mn[2];
            (dx * dx + dy * dy + dz * dz).sqrt() <= 8.0
        })
        .collect();
    let use_bounds: Vec<&([f32; 3], [f32; 3])> = if !normal_bounds.is_empty() {
        normal_bounds
    } else {
        mesh_bounds.iter().collect()
    };
    for (mn, mx) in use_bounds {
        for a in 0..3 {
            bmin[a] = bmin[a].min(mn[a]);
            bmax[a] = bmax[a].max(mx[a]);
        }
    }
    if !bmin[0].is_finite() {
        bmin = [-0.5, 0.0, -0.5];
        bmax = [0.5, 1.6, 0.5];
    }

    // Build flattened hierarchy tree for left panel
    let mut root_tfs: Vec<i64> = transforms
        .iter()
        .filter(|(_, td)| td.parent_tf_id == 0 || !transforms.contains_key(&td.parent_tf_id))
        .map(|(&id, _)| id)
        .collect();
    root_tfs.sort();

    let avatar_name = root_tfs
        .first()
        .and_then(|tf| transforms.get(tf))
        .and_then(|td| go_names.get(&td.go_id))
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| file_name.trim_end_matches(".vrca").to_string());

    let mut scene_nodes: Vec<SceneNodeInfo> = Vec::new();
    let mut visited_tfs: HashSet<i64> = HashSet::new();
    for rtf in root_tfs {
        collect_scene_nodes(
            rtf,
            0,
            0,
            &transforms,
            &go_names,
            &go_active,
            &go_to_mesh_indices,
            &mut visited_tfs,
            &mut scene_nodes,
        );
    }

    let total_bs: usize = all_blendshapes.iter().map(|b| b.shapes.len()).sum();
    let vram_mb = (total_vram_bytes as f64) / (1024.0 * 1024.0);
    let bones = transforms.len();
    let pc_rank = estimate_vrchat_pc_rank(
        total_tris,
        skinned_count,
        static_count,
        material_slots,
        vram_mb,
        bones,
    );

    // Build interactive VRChat Radial Wheel + FX Toggle payload
    let wheel = vrc_model.as_ref().and_then(|vm| {
        build_wheel_payload(vm, &transforms, &go_to_mesh_indices)
    });

    Ok(AvatarScenePayload {
        file_name,
        file_size,
        uncompressed_size,
        unity_version,
        target_platform,
        avatar_name,
        elapsed_ms: t0.elapsed().as_millis() as u64,
        stats: PerformanceStats {
            pc_rank: pc_rank.to_string(),
            triangles: total_tris,
            vertices: total_verts,
            skinned_meshes: skinned_count,
            static_meshes: static_count,
            material_slots,
            unique_materials: materials.len(),
            unique_textures: tex_infos.len(),
            texture_vram_mb: (vram_mb * 100.0).round() / 100.0,
            bones,
            blendshapes: total_bs,
            total_objects,
        },
        bounds_min: bmin,
        bounds_max: bmax,
        nodes: scene_nodes,
        meshes: render_meshes,
        materials,
        textures: tex_infos,
        blendshapes: all_blendshapes,
        wheel,
    })
}

pub fn export_texture_png(vrca_path: &Path, texture_path_id: i64, out_png: &Path) -> Result<(usize, usize), String> {
    let bundle = UnityFsBundle::inspect(vrca_path)?;
    let nodes = bundle.extract_serialized_nodes(vrca_path)?;
    let primary_node = nodes
        .into_iter()
        .find(|n| !n.node.name.ends_with(".resS") && !n.node.name.ends_with(".resource"))
        .ok_or_else(|| "未找到 SerializedFile".to_string())?;
    let asset = SerializedAssetFile::parse(primary_node.node.index, primary_node.node.name, primary_node.bytes)?;
    let obj = asset
        .objects
        .get(&texture_path_id)
        .ok_or_else(|| "未找到指定贴图对象".to_string())?;
    let t = asset.read_object(obj)?;
    let w = t.get("m_Width").and_then(|v| v.as_i64()).unwrap_or(0) as usize;
    let h = t.get("m_Height").and_then(|v| v.as_i64()).unwrap_or(0) as usize;
    let fmt = t.get("m_TextureFormat").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let raw = match t.get("image data") {
        Some(TtValue::Bytes(b)) if !b.is_empty() => b.clone(),
        _ => {
            let sd = t.get("m_StreamData").ok_or_else(|| "贴图无数据".to_string())?;
            let off = sd.get("offset").and_then(|v| v.as_u64()).unwrap_or(0);
            let sz = sd.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let sp = sd.get("path").and_then(|v| v.as_str()).unwrap_or_default();
            let ranges = bundle.extract_node_ranges(vrca_path, &[(sp, off, sz)])?;
            ranges.into_iter().next().unwrap_or_default()
        }
    };
    let rgba = decode_unity_texture_to_rgba(&raw, w, h, fmt)
        .ok_or_else(|| format!("暂不支持解码此贴图格式 ({})", texture_format_name(fmt)))?;
    let png = encode_rgba_png(&rgba, w, h).ok_or_else(|| "PNG 编码失败".to_string())?;
    std::fs::write(out_png, &png).map_err(|e| format!("写入 PNG 失败: {e}"))?;
    Ok((w, h))
}

fn estimate_vrchat_pc_rank(
    tris: u64,
    skinned: usize,
    static_m: usize,
    mat_slots: usize,
    vram_mb: f64,
    bones: usize,
) -> &'static str {
    let mut level = 0u8; // 0=Excellent, 1=Good, 2=Medium, 3=Poor, 4=Very Poor
    level = level.max(if tris <= 32_000 { 0 } else if tris <= 70_000 { 2 } else { 4 });
    level = level.max(if skinned <= 1 { 0 } else if skinned <= 2 { 1 } else if skinned <= 8 { 2 } else if skinned <= 16 { 3 } else { 4 });
    level = level.max(if static_m <= 4 { 0 } else if static_m <= 8 { 1 } else if static_m <= 16 { 2 } else if static_m <= 24 { 3 } else { 4 });
    level = level.max(if mat_slots <= 4 { 0 } else if mat_slots <= 8 { 1 } else if mat_slots <= 16 { 2 } else if mat_slots <= 32 { 3 } else { 4 });
    level = level.max(if vram_mb <= 40.0 { 0 } else if vram_mb <= 75.0 { 1 } else if vram_mb <= 110.0 { 2 } else if vram_mb <= 150.0 { 3 } else { 4 });
    level = level.max(if bones <= 75 { 0 } else if bones <= 150 { 1 } else if bones <= 256 { 2 } else if bones <= 400 { 3 } else { 4 });
    match level {
        0 => "Excellent",
        1 => "Good",
        2 => "Medium",
        3 => "Poor",
        _ => "Very Poor",
    }
}

fn collect_scene_nodes(
    tf_id: i64,
    parent_go_id: i64,
    depth: usize,
    transforms: &HashMap<i64, TransformData>,
    go_names: &HashMap<i64, String>,
    go_active: &HashMap<i64, bool>,
    go_to_meshes: &HashMap<i64, Vec<usize>>,
    visited: &mut HashSet<i64>,
    out: &mut Vec<SceneNodeInfo>,
) {
    if depth > 64 || !visited.insert(tf_id) {
        return;
    }
    let Some(td) = transforms.get(&tf_id) else {
        return;
    };
    let go_id = td.go_id;
    let name = go_names.get(&go_id).cloned().unwrap_or_else(|| format!("Node_{go_id}"));
    let active = go_active.get(&go_id).copied().unwrap_or(true);
    let mesh_indices = go_to_meshes.get(&go_id).cloned().unwrap_or_default();
    out.push(SceneNodeInfo {
        id: go_id.to_string(),
        parent_id: if parent_go_id != 0 {
            parent_go_id.to_string()
        } else {
            String::new()
        },
        name,
        active,
        depth,
        mesh_indices,
    });
    for &cid in &td.children_tf_ids {
        collect_scene_nodes(
            cid,
            go_id,
            depth + 1,
            transforms,
            go_names,
            go_active,
            go_to_meshes,
            visited,
            out,
        );
    }
}

fn parse_pending_mesh(
    mesh_id: i64,
    t: &TtValue,
    stream_reqs: &mut Vec<(String, u64, usize)>,
) -> Option<PendingMesh> {
    let name = t.get("m_Name").and_then(|v| v.as_str()).unwrap_or_default();
    let vd = t.get("m_VertexData")?;
    let vertex_count = vd.get("m_VertexCount").and_then(|v| v.as_i64()).unwrap_or(0) as usize;
    if vertex_count == 0 || vertex_count > 2_000_000 {
        return None;
    }
    let mut channels = Vec::new();
    if let Some(arr) = vd.get("m_Channels").and_then(unwrap_array) {
        for ch in arr {
            let stream = ch.get("stream").and_then(|v| v.as_i64()).unwrap_or(0) as u8;
            let offset = ch.get("offset").and_then(|v| v.as_i64()).unwrap_or(0) as u8;
            let format = ch.get("format").and_then(|v| v.as_i64()).unwrap_or(0) as u8;
            let dim = ch.get("dimension").and_then(|v| v.as_i64()).unwrap_or(0) as u8;
            channels.push((stream, offset, format, dim));
        }
    }
    let inline_vb = match vd.get("m_DataSize") {
        Some(TtValue::Bytes(b)) if !b.is_empty() => b.clone(),
        _ => Vec::new(),
    };
    let mut stream_req_idx = None;
    if inline_vb.is_empty() {
        if let Some(sd) = t.get("m_StreamData") {
            let s_off = sd.get("offset").and_then(|v| v.as_u64()).unwrap_or(0);
            let s_size = sd.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let s_path = sd.get("path").and_then(|v| v.as_str()).unwrap_or_default();
            if s_size > 0 && s_size <= 128 * 1024 * 1024 && !s_path.is_empty() {
                stream_req_idx = Some(stream_reqs.len());
                stream_reqs.push((s_path, s_off, s_size));
            }
        }
    }
    if inline_vb.is_empty() && stream_req_idx.is_none() {
        return None;
    }

    let index_format = t.get("m_IndexFormat").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let index_bytes = match t.get("m_IndexBuffer") {
        Some(TtValue::Bytes(b)) => b.clone(),
        Some(other) => unwrap_array(other)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_i64().map(|n| n as u8))
                    .collect()
            })
            .unwrap_or_default(),
        None => Vec::new(),
    };

    let mut submeshes = Vec::new();
    if let Some(arr) = t.get("m_SubMeshes").and_then(unwrap_array) {
        for sm in arr {
            let first_byte = sm.get("firstByte").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let index_count = sm.get("indexCount").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let topology = sm.get("topology").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            let base_vertex = sm.get("baseVertex").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            submeshes.push((first_byte, index_count, topology, base_vertex));
        }
    }

    let mut blendshapes = Vec::new();
    if let Some(shapes) = t.get("m_Shapes") {
        if let Some(arr) = shapes.get("channels").and_then(unwrap_array) {
            for ch in arr {
                if let Some(sname) = ch.get("name").and_then(|v| v.as_str()) {
                    if !sname.is_empty() {
                        blendshapes.push(sname);
                    }
                }
            }
        }
    }

    let mut bind_poses: Vec<[f32; 16]> = Vec::new();
    if let Some(arr) = t.get("m_BindPose").and_then(unwrap_array) {
        bind_poses.reserve(arr.len());
        for m in arr {
            let e = |k: &str| m.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            // Unity Matrix4x4f e{row}{col} -> column-major [col0, col1, col2, col3]
            bind_poses.push([
                e("e00"), e("e10"), e("e20"), e("e30"),
                e("e01"), e("e11"), e("e21"), e("e31"),
                e("e02"), e("e12"), e("e22"), e("e32"),
                e("e03"), e("e13"), e("e23"), e("e33"),
            ]);
        }
    }

    let mut legacy_skin: Vec<([f32; 4], [u32; 4])> = Vec::new();
    if let Some(arr) = t.get("m_Skin").and_then(unwrap_array) {
        if arr.len() == vertex_count {
            legacy_skin.reserve(arr.len());
            for bw in arr {
                let wf = |k: &str| bw.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let bi = |k: &str| bw.get(k).and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32;
                legacy_skin.push((
                    [wf("weight[0]"), wf("weight[1]"), wf("weight[2]"), wf("weight[3]")],
                    [bi("boneIndex[0]"), bi("boneIndex[1]"), bi("boneIndex[2]"), bi("boneIndex[3]")],
                ));
            }
        }
    }

    Some(PendingMesh {
        mesh_id,
        name,
        vertex_count,
        channels,
        inline_vb,
        stream_req_idx,
        index_format,
        index_bytes,
        submeshes,
        blendshapes,
        bind_poses,
        legacy_skin,
    })
}

fn channel_elem_size(fmt: u8) -> usize {
    match fmt {
        0 => 4,  // Float32
        1 => 2,  // Float16
        2 => 1,  // UNorm8
        3 => 1,  // SNorm8
        4 => 2,  // UNorm16
        5 => 2,  // SNorm16
        6 => 1,  // UInt8
        7 => 1,  // SInt8
        8 => 2,  // UInt16
        9 => 2,  // SInt16
        10 => 4, // UInt32
        11 => 4, // SInt32
        _ => 4,
    }
}

fn f16_to_f32(bits: u16) -> f32 {
    let sign = ((bits >> 15) & 1) as u32;
    let exp = ((bits >> 10) & 0x1F) as u32;
    let mant = (bits & 0x3FF) as u32;
    let f_bits = if exp == 0 {
        if mant == 0 {
            sign << 31
        } else {
            let mut m = mant;
            let mut e = 127 - 14;
            while (m & 0x400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x3FF;
            (sign << 31) | (e << 23) | (m << 13)
        }
    } else if exp == 31 {
        (sign << 31) | (0xFF << 23) | (mant << 13)
    } else {
        (sign << 31) | ((exp + (127 - 15)) << 23) | (mant << 13)
    };
    f32::from_bits(f_bits)
}

fn read_channel_f32(vb: &[u8], off: usize, fmt: u8) -> f32 {
    match fmt {
        0 => {
            if off + 4 <= vb.len() {
                f32::from_le_bytes([vb[off], vb[off + 1], vb[off + 2], vb[off + 3]])
            } else {
                0.0
            }
        }
        1 => {
            if off + 2 <= vb.len() {
                f16_to_f32(u16::from_le_bytes([vb[off], vb[off + 1]]))
            } else {
                0.0
            }
        }
        2 => vb.get(off).map(|&b| b as f32 / 255.0).unwrap_or(0.0),
        3 => vb.get(off).map(|&b| (b as i8) as f32 / 127.0).unwrap_or(0.0),
        4 => {
            if off + 2 <= vb.len() {
                u16::from_le_bytes([vb[off], vb[off + 1]]) as f32 / 65535.0
            } else {
                0.0
            }
        }
        5 => {
            if off + 2 <= vb.len() {
                i16::from_le_bytes([vb[off], vb[off + 1]]) as f32 / 32767.0
            } else {
                0.0
            }
        }
        _ => 0.0,
    }
}

fn read_channel_u32(vb: &[u8], off: usize, fmt: u8) -> u32 {
    match fmt {
        2 | 6 => vb.get(off).copied().unwrap_or(0) as u32,
        3 | 7 => vb.get(off).map(|&b| (b as i8).max(0) as u32).unwrap_or(0),
        4 | 8 => {
            if off + 2 <= vb.len() {
                u16::from_le_bytes([vb[off], vb[off + 1]]) as u32
            } else {
                0
            }
        }
        5 | 9 => {
            if off + 2 <= vb.len() {
                i16::from_le_bytes([vb[off], vb[off + 1]]).max(0) as u32
            } else {
                0
            }
        }
        10 | 11 => {
            if off + 4 <= vb.len() {
                u32::from_le_bytes([vb[off], vb[off + 1], vb[off + 2], vb[off + 3]])
            } else {
                0
            }
        }
        0 => read_channel_f32(vb, off, 0).max(0.0) as u32,
        _ => 0,
    }
}

fn decode_mesh_buffers(
    pm: &PendingMesh,
    vb: &[u8],
) -> Option<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<Vec<u32>>, Vec<([f32; 4], [u32; 4])>)> {
    let mut stream_strides = [0usize; 4];
    for &(stream, offset, fmt, dim_raw) in &pm.channels {
        let dim = (dim_raw & 0x0F) as usize;
        if dim == 0 || (stream as usize) >= 4 {
            continue;
        }
        let end = offset as usize + dim * channel_elem_size(fmt);
        if end > stream_strides[stream as usize] {
            stream_strides[stream as usize] = end;
        }
    }
    let mut stream_offsets = [0usize; 4];
    let mut cursor = 0usize;
    for s in 0..4 {
        stream_offsets[s] = cursor;
        if stream_strides[s] > 0 {
            let bytes = stream_strides[s].saturating_mul(pm.vertex_count);
            cursor = (cursor + bytes + 15) & !15;
        }
    }

    let &(pos_s, pos_off, pos_fmt, pos_dim) = pm.channels.first()?;
    if (pos_dim & 0x0F) < 3 || stream_strides[pos_s as usize] == 0 {
        return None;
    }
    let pos_stride = stream_strides[pos_s as usize];
    let pos_base = stream_offsets[pos_s as usize];
    if pos_base + pm.vertex_count * pos_stride > vb.len() {
        return None;
    }

    let pos_esz = channel_elem_size(pos_fmt);
    let mut positions = vec![0.0f32; pm.vertex_count * 3];
    for v in 0..pm.vertex_count {
        let base = pos_base + v * pos_stride + pos_off as usize;
        positions[v * 3] = read_channel_f32(vb, base, pos_fmt);
        positions[v * 3 + 1] = read_channel_f32(vb, base + pos_esz, pos_fmt);
        positions[v * 3 + 2] = read_channel_f32(vb, base + pos_esz * 2, pos_fmt);
    }

    // Channel 1: Normals
    let mut normals = Vec::new();
    if let Some(&(ns, noff, nfmt, ndim)) = pm.channels.get(1) {
        let nd = (ndim & 0x0F) as usize;
        let nstride = stream_strides[ns as usize];
        let nbase = stream_offsets[ns as usize];
        if nd >= 3 && nstride > 0 && nbase + pm.vertex_count * nstride <= vb.len() {
            let nesz = channel_elem_size(nfmt);
            normals = vec![0.0f32; pm.vertex_count * 3];
            for v in 0..pm.vertex_count {
                let base = nbase + v * nstride + noff as usize;
                normals[v * 3] = read_channel_f32(vb, base, nfmt);
                normals[v * 3 + 1] = read_channel_f32(vb, base + nesz, nfmt);
                normals[v * 3 + 2] = read_channel_f32(vb, base + nesz * 2, nfmt);
            }
        }
    }

    // Channel 4: UV0
    let mut uvs = vec![0.0f32; pm.vertex_count * 2];
    if let Some(&(us, uoff, ufmt, udim)) = pm.channels.get(4) {
        let ud = (udim & 0x0F) as usize;
        let ustride = stream_strides[us as usize];
        let ubase = stream_offsets[us as usize];
        if ud >= 2 && ustride > 0 && ubase + pm.vertex_count * ustride <= vb.len() {
            let uesz = channel_elem_size(ufmt);
            for v in 0..pm.vertex_count {
                let base = ubase + v * ustride + uoff as usize;
                uvs[v * 2] = read_channel_f32(vb, base, ufmt);
                // Texture decoder outputs top-down PNG; Unity V=0 is bottom -> WebGL top-down V = 1 - v
                uvs[v * 2 + 1] = 1.0 - read_channel_f32(vb, base + uesz, ufmt);
            }
        }
    }

    // Channel 12: BlendWeight, Channel 13: BlendIndices (Unity 2019-2022)
    let mut skin_data: Vec<([f32; 4], [u32; 4])> = Vec::new();
    if let (Some(&(ws, woff, wfmt, wdim)), Some(&(is, ioff, ifmt, idim))) =
        (pm.channels.get(12), pm.channels.get(13))
    {
        let wd = (wdim & 0x0F) as usize;
        let id = (idim & 0x0F) as usize;
        let wstride = stream_strides[ws as usize];
        let wbase = stream_offsets[ws as usize];
        let istride = stream_strides[is as usize];
        let ibase = stream_offsets[is as usize];
        if wd > 0
            && id > 0
            && wstride > 0
            && istride > 0
            && wbase + pm.vertex_count * wstride <= vb.len()
            && ibase + pm.vertex_count * istride <= vb.len()
        {
            let wesz = channel_elem_size(wfmt);
            let iesz = channel_elem_size(ifmt);
            let n_inf = wd.min(id).min(4);
            skin_data.reserve(pm.vertex_count);
            for v in 0..pm.vertex_count {
                let wb = wbase + v * wstride + woff as usize;
                let ib = ibase + v * istride + ioff as usize;
                let mut w4 = [0.0f32; 4];
                let mut i4 = [0u32; 4];
                for k in 0..n_inf {
                    w4[k] = read_channel_f32(vb, wb + k * wesz, wfmt);
                    i4[k] = read_channel_u32(vb, ib + k * iesz, ifmt);
                }
                skin_data.push((w4, i4));
            }
        }
    }
    if skin_data.is_empty() && pm.legacy_skin.len() == pm.vertex_count {
        skin_data = pm.legacy_skin.clone();
    }

    // Indices per submesh
    let idx_sz = if pm.index_format == 1 { 4usize } else { 2usize };
    let mut sub_indices = Vec::new();
    let submeshes: Vec<(usize, usize, i32, i32)> = if pm.submeshes.is_empty() {
        vec![(0, pm.index_bytes.len() / idx_sz, 0, 0)]
    } else {
        pm.submeshes.clone()
    };

    for (first_byte, index_count, topology, base_vertex) in submeshes {
        if topology != 0 || index_count < 3 {
            sub_indices.push(Vec::new());
            continue;
        }
        let end_byte = first_byte.saturating_add(index_count.saturating_mul(idx_sz));
        if end_byte > pm.index_bytes.len() {
            sub_indices.push(Vec::new());
            continue;
        }
        let mut out_idx = Vec::with_capacity(index_count);
        for k in 0..index_count {
            let o = first_byte + k * idx_sz;
            let raw_i = if idx_sz == 4 {
                u32::from_le_bytes([
                    pm.index_bytes[o],
                    pm.index_bytes[o + 1],
                    pm.index_bytes[o + 2],
                    pm.index_bytes[o + 3],
                ]) as i64
            } else {
                u16::from_le_bytes([pm.index_bytes[o], pm.index_bytes[o + 1]]) as i64
            };
            let final_i = (raw_i + base_vertex as i64).max(0) as u32;
            if (final_i as usize) < pm.vertex_count {
                out_idx.push(final_i);
            } else {
                out_idx.push(0);
            }
        }
        sub_indices.push(out_idx);
    }

    Some((positions, normals, uvs, sub_indices, skin_data))
}

fn unwrap_pair(v: &TtValue) -> Option<(&TtValue, &TtValue)> {
    match v.unwrap_data() {
        TtValue::Pair(p) => Some((&p.0, &p.1)),
        TtValue::Object(_) => Some((v.get("first")?, v.get("second")?)),
        _ => None,
    }
}

fn tex_prop_priority(key: &str) -> u8 {
    match key {
        "_MainTex" | "_BaseMap" | "_Albedo" | "_BaseColorMap" | "_MainTex0" | "_Diffuse"
        | "_DiffuseTex" | "_ColorTex" => return 100,
        _ => {}
    }
    let low = key.to_ascii_lowercase();
    let is_aux = low.contains("normal")
        || low.contains("bump")
        || low.contains("mask")
        || low.contains("matcap")
        || low.contains("shadow")
        || low.contains("shade")
        || low.contains("outline")
        || low.contains("emission")
        || low.contains("emissive")
        || low.contains("rim")
        || low.contains("metal")
        || low.contains("rough")
        || low.contains("smooth")
        || low.contains("gloss")
        || low.contains("occlusion")
        || low.contains("ao")
        || low.contains("alpha")
        || low.contains("dissolve")
        || low.contains("noise")
        || low.contains("ramp")
        || low.contains("lut")
        || low.contains("gradient")
        || low.contains("detail")
        || low.contains("2nd")
        || low.contains("3rd")
        || low.contains("backface")
        || low.contains("fur")
        || low.contains("glitter")
        || low.contains("sparkle")
        || low.contains("audio");
    if !is_aux
        && (low.contains("maintex")
            || low.contains("basemap")
            || low.contains("albedo")
            || low.contains("diffuse")
            || low.contains("basecolor")
            || low.contains("colortex"))
    {
        return 80;
    }
    if !is_aux && (low.contains("main") || low.contains("base") || low.contains("color")) {
        return 50;
    }
    if !is_aux {
        return 20;
    }
    5
}

fn parse_material_props(mat_name: &str, shader_name: &str, t: &TtValue) -> ParsedMat {
    let mut color = [1.0f32, 1.0, 1.0, 1.0];
    let mut best_tex_id = 0i64;
    let mut best_prio = 0u8;
    let mut bump_tex_id = 0i64;
    let mut bump_prio = 0u8;
    let mut bump_scale = 1.0f32;

    let mut matcap_tex_id = 0i64;
    let mut matcap_color = [1.0f32, 1.0, 1.0, 1.0];
    let mut explicit_matcap_blend: Option<f32> = None;
    let mut use_matcap = false;

    let mut emission_tex_id = 0i64;
    let mut emission_color = [0.0f32, 0.0, 0.0];
    let mut explicit_use_emission: Option<bool> = None;
    let mut explicit_emission_strength: Option<f32> = None;

    let mut alpha_mask_id = 0i64;
    let mut alpha_mask_mode = 0i32;

    let mut shadow_color = [0.78f32, 0.74, 0.82];
    let mut shadow_border = 0.5f32;
    let mut shadow_blur = 0.15f32;
    let mut has_toon_props = false;

    let mut metallic = 0.0f32;
    let mut smoothness = 0.35f32;
    let mut has_pbr_props = false;
    let mut has_metallic_map = false;

    let mut alpha_cutoff = 0.05f32;
    let mut explicit_trans_flag = false;
    let mut explicit_cutout_flag = false;
    let mut zwrite_on: Option<bool> = None;

    let render_queue = t
        .get("m_CustomRenderQueue")
        .and_then(|v| v.as_i64())
        .unwrap_or(-1);

    let low_name = mat_name.to_ascii_lowercase();
    let low_shader = shader_name.to_ascii_lowercase();

    let shader_is_transparent = low_shader.contains("transparent")
        || low_shader.contains("refraction")
        || low_shader.contains("gem")
        || low_shader.contains("fade")
        || low_shader.contains("glass")
        || low_shader.contains("particles")
        || low_shader.contains("additive");
    let shader_is_cutout = low_shader.contains("cutout") || low_shader.contains("alphatest");
    let shader_is_glass = low_shader.contains("refraction")
        || low_shader.contains("gem")
        || low_shader.contains("glass");

    let is_core_opaque = low_name.contains("face")
        || low_name.contains("skin")
        || low_name.contains("body")
        || low_name.contains("head")
        || low_name.contains("mouth")
        || low_name.contains("teeth")
        || low_name.contains("tongue")
        || low_name.contains("hair")
        || low_name.contains("eye")
        || low_name.contains("cloth")
        || low_name.contains("skirt")
        || low_name.contains("shirt")
        || low_name.contains("shoe")
        || low_name.contains("sock")
        || low_name.contains("wing")
        || low_name.contains("horn")
        || low_name.contains("tail");

    let name_is_glass = low_name.contains("glass")
        || low_name.contains("lens")
        || low_name.contains("goggle")
        || low_name.contains("spectacle")
        || low_name.contains("megane")
        || mat_name.contains("眼镜")
        || mat_name.contains("镜片");

    let is_name_trans = name_is_glass
        || (!is_core_opaque
            && (low_name.contains("blush")
                || low_name.contains("cheek")
                || low_name.contains("aura")
                || low_name.contains("halo")
                || low_name.contains("transparent")
                || low_name.contains("clear")
                || low_name.contains("water")
                || low_name.contains("ghost")));

    if let Some(sp) = t.get("m_SavedProperties") {
        if let Some(floats) = sp.get("m_Floats").and_then(unwrap_array) {
            for item in floats {
                let Some((k_val, f_val)) = unwrap_pair(item) else {
                    continue;
                };
                let k = k_val.as_str().unwrap_or_default();
                let fv = f_val.as_f64().unwrap_or(0.0) as f32;
                match k.as_str() {
                    "_BumpScale" | "_NormalScale" => bump_scale = fv.clamp(0.0, 3.0),
                    "_Cutoff" | "_AlphaCutoff" | "_AlphaClipThreshold" => {
                        alpha_cutoff = fv.clamp(0.01, 0.90);
                    }
                    "_Mode" | "_RenderingMode" => {
                        if fv >= 1.9 {
                            explicit_trans_flag = true;
                        } else if (fv - 1.0).abs() < 0.2 {
                            explicit_cutout_flag = true;
                        }
                    }
                    "_Surface" | "_TransparentMode" => {
                        if fv >= 0.9 {
                            explicit_trans_flag = true;
                        }
                    }
                    "_ZWrite" => {
                        zwrite_on = Some(fv >= 0.5);
                    }
                    "_UseShadow" => {
                        if fv >= 0.5 {
                            has_toon_props = true;
                        }
                    }
                    "_ShadowBorder" => {
                        shadow_border = fv.clamp(0.0, 1.0);
                        has_toon_props = true;
                    }
                    "_ShadowBlur" => shadow_blur = fv.clamp(0.02, 1.0),
                    "_UseMatCap" | "_MatcapEnable" => {
                        if fv >= 0.5 {
                            use_matcap = true;
                        }
                    }
                    "_MatCapBlend" | "_MatcapBlend" | "_MatCapStrength" | "_MatcapStrength" => {
                        explicit_matcap_blend = Some(fv.clamp(0.0, 1.0));
                    }
                    "_UseEmission" | "_EnableEmission" | "_EmissionEnabled" => {
                        explicit_use_emission = Some(fv >= 0.5);
                    }
                    "_EmissionStrength" | "_EmissionBlend" | "_EmissionPower" => {
                        explicit_emission_strength = Some(fv.clamp(0.0, 2.0));
                    }
                    "_AlphaMaskMode" => alpha_mask_mode = fv.round() as i32,
                    "_Metallic" => {
                        metallic = fv.clamp(0.0, 1.0);
                        if metallic > 0.15 {
                            has_pbr_props = true;
                        }
                    }
                    "_Glossiness" | "_Smoothness" => {
                        smoothness = fv.clamp(0.0, 1.0);
                        if smoothness > 0.45 {
                            has_pbr_props = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(colors) = sp.get("m_Colors").and_then(unwrap_array) {
            for item in colors {
                let Some((k_val, c)) = unwrap_pair(item) else {
                    continue;
                };
                let k = k_val.as_str().unwrap_or_default();
                let r = c.get("r").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                let g = c.get("g").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                let b = c.get("b").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                let a = c.get("a").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                match k.as_str() {
                    "_Color" | "_BaseColor" | "_MainColor" => {
                        color = [
                            r.clamp(0.0, 2.0),
                            g.clamp(0.0, 2.0),
                            b.clamp(0.0, 2.0),
                            if a <= 0.005 { 1.0 } else { a.clamp(0.0, 1.0) },
                        ];
                    }
                    "_ShadowColor" | "_1st_ShadeColor" | "_ShadeColor" => {
                        shadow_color = [r.clamp(0.15, 1.0), g.clamp(0.15, 1.0), b.clamp(0.15, 1.0)];
                        has_toon_props = true;
                    }
                    "_MatCapColor" | "_MatcapColor" => {
                        matcap_color = [r.clamp(0.0, 2.0), g.clamp(0.0, 2.0), b.clamp(0.0, 2.0), a.clamp(0.0, 1.0)];
                    }
                    "_EmissionColor" => {
                        emission_color = [r.clamp(0.0, 3.0), g.clamp(0.0, 3.0), b.clamp(0.0, 3.0)];
                    }
                    _ => {}
                }
            }
        }
        if let Some(texs) = sp.get("m_TexEnvs").and_then(unwrap_array) {
            for item in texs {
                let Some((k_val, s)) = unwrap_pair(item) else {
                    continue;
                };
                let k = k_val.as_str().unwrap_or_default();
                let tid = read_pptr_id(s.get("m_Texture"));
                if tid == 0 {
                    continue;
                }
                let prio = tex_prop_priority(&k);
                if prio > best_prio {
                    best_prio = prio;
                    best_tex_id = tid;
                }
                let low_k = k.to_ascii_lowercase();
                let bp = if k == "_BumpMap" || k == "_NormalMap" {
                    100
                } else if low_k.contains("bumpmap") || low_k.contains("normalmap") {
                    70
                } else if (low_k.contains("bump") || low_k.contains("normal")) && !low_k.contains("mask") {
                    40
                } else {
                    0
                };
                if bp > bump_prio {
                    bump_prio = bp;
                    bump_tex_id = tid;
                }
                if (k == "_MatCapTex" || k == "_Matcap" || k == "_MatcapTex") && matcap_tex_id == 0 {
                    matcap_tex_id = tid;
                }
                if (k == "_EmissionMap" || k == "_EmissiveTex") && emission_tex_id == 0 {
                    emission_tex_id = tid;
                }
                if k == "_AlphaMask" && alpha_mask_id == 0 {
                    alpha_mask_id = tid;
                }
                if k == "_MetallicGlossMap" || k == "_MetallicMap" || k == "_SpecGlossMap" {
                    has_pbr_props = true;
                    has_metallic_map = true;
                }
            }
        }
    }

    let mut matcap_blend = explicit_matcap_blend.unwrap_or(if use_matcap { 0.45 } else { 0.0 });
    if !use_matcap || matcap_tex_id == 0 || matcap_blend <= 0.01 {
        matcap_tex_id = 0;
        matcap_blend = 0.0;
    }

    let is_poiyomi = low_shader.contains("poiyomi");
    let em_strength = match explicit_emission_strength {
        Some(s) => s,
        None => if is_poiyomi { 0.0 } else { 1.0 },
    };
    let use_emission = match explicit_use_emission {
        Some(flag) => flag && em_strength > 0.02,
        None => {
            emission_tex_id != 0
                && em_strength > 0.02
                && (emission_color[0] + emission_color[1] + emission_color[2]) > 0.08
        }
    };
    // Never blast solid untextured emission onto whole meshes unless explicitly intended with a map
    if !use_emission || (emission_tex_id == 0 && (is_core_opaque || em_strength <= 0.05)) {
        emission_tex_id = 0;
        emission_color = [0.0, 0.0, 0.0];
    } else {
        let sc = em_strength.min(1.1);
        emission_color = [
            (emission_color[0] * sc).min(1.3),
            (emission_color[1] * sc).min(1.3),
            (emission_color[2] * sc).min(1.3),
        ];
    }

    let is_glass = shader_is_glass || name_is_glass;
    // LilToon Stencil face/hair materials often use Hidden/lilToonTransparent with _ZWrite=1;
    // only put materials in the depthMask(false) transparent pass when actually translucent.
    let writes_depth = zwrite_on == Some(true);
    let transparent = is_glass
        || color[3] < 0.95
        || is_name_trans
        || (!is_core_opaque
            && !writes_depth
            && (shader_is_transparent || (render_queue >= 3000 && explicit_trans_flag)));
    let cutout = !transparent && (shader_is_cutout || explicit_cutout_flag || alpha_mask_mode >= 1);

    // Per-material auto routing: JP Toon (lilToon/MToon/UTS/Poiyomi Toon) vs Western PBR (Standard/URP/Metallic Poiyomi)
    let is_skin_or_face = low_name.contains("face")
        || low_name.contains("skin")
        || low_name.contains("body")
        || low_name.contains("head");
    let shader_kind = if low_shader.contains("liltoon")
        || low_shader.contains("mtoon")
        || low_shader.contains("uts")
        || low_shader.contains("arktoon")
    {
        if metallic > 0.55 && smoothness > 0.6 && !is_skin_or_face {
            "pbr"
        } else {
            "toon"
        }
    } else if is_poiyomi {
        if (metallic > 0.25 || has_metallic_map) && !is_skin_or_face {
            "pbr"
        } else {
            "toon"
        }
    } else if low_shader.contains("standard")
        || low_shader.contains("universal")
        || low_shader.contains("urp/lit")
        || (has_pbr_props && !has_toon_props && !is_skin_or_face)
    {
        "pbr"
    } else {
        "toon"
    };

    ParsedMat {
        name: mat_name.to_string(),
        shader_name: shader_name.to_string(),
        shader_kind: shader_kind.to_string(),
        color,
        main_tex_id: best_tex_id,
        bump_tex_id,
        bump_scale,
        matcap_tex_id,
        matcap_color,
        matcap_blend,
        emission_tex_id,
        emission_color,
        alpha_mask_id,
        alpha_mask_mode,
        shadow_color,
        shadow_border,
        shadow_blur,
        metallic,
        smoothness,
        alpha_cutoff,
        cutout,
        transparent,
        is_glass,
    }
}

fn collect_subtree_meshes_by_tf(
    tf_id: i64,
    transforms: &HashMap<i64, TransformData>,
    go_to_mesh_indices: &HashMap<i64, Vec<usize>>,
    out: &mut Vec<usize>,
    depth: usize,
) {
    if depth > 64 {
        return;
    }
    let Some(td) = transforms.get(&tf_id) else {
        return;
    };
    if let Some(ms) = go_to_mesh_indices.get(&td.go_id) {
        for &mi in ms {
            if !out.contains(&mi) {
                out.push(mi);
            }
        }
    }
    for &cid in &td.children_tf_ids {
        collect_subtree_meshes_by_tf(cid, transforms, go_to_mesh_indices, out, depth + 1);
    }
}

fn build_wheel_payload(
    vm: &AvatarBundleModel,
    transforms: &HashMap<i64, TransformData>,
    go_to_mesh_indices: &HashMap<i64, Vec<usize>>,
) -> Option<WheelPayload> {
    if vm.menus.is_empty() {
        return None;
    }
    let root_menu_id = vm
        .root_menu_ids
        .first()
        .copied()
        .or_else(|| vm.menus.keys().next().copied())
        .unwrap_or(0);
    if root_menu_id == 0 {
        return None;
    }

    let mut menus: Vec<WheelMenuPayload> = vm
        .menus
        .values()
        .map(|m| WheelMenuPayload {
            id: m.path_id.to_string(),
            name: m.name.clone(),
            controls: m
                .controls
                .iter()
                .map(|c| WheelControlPayload {
                    name: c.name.clone(),
                    control_type: c.control_type,
                    parameter: c.parameter.clone(),
                    value: c.value,
                    sub_parameters: c.sub_parameters.clone(),
                    submenu_id: if c.submenu_id != 0 {
                        c.submenu_id.to_string()
                    } else {
                        String::new()
                    },
                    icon_id: if c.icon_id != 0 {
                        c.icon_id.to_string()
                    } else {
                        String::new()
                    },
                })
                .collect(),
        })
        .collect();
    menus.sort_by(|a, b| a.id.cmp(&b.id));

    let mut params: Vec<WheelParamPayload> = vm
        .expr_params
        .iter()
        .map(|p| WheelParamPayload {
            name: p.name.clone(),
            value_type: p.value_type,
            default_value: p.default_value,
        })
        .collect();
    let mut known_params: HashSet<String> = params.iter().map(|p| p.name.clone()).collect();
    for ctrl in &vm.controllers {
        if !ctrl.is_active_playable {
            continue;
        }
        for (pname, (_ptype, def_v)) in &ctrl.param_defaults {
            if !pname.is_empty() && known_params.insert(pname.clone()) {
                params.push(WheelParamPayload {
                    name: pname.clone(),
                    value_type: 1,
                    default_value: *def_v,
                });
            }
        }
    }

    // Map hierarchy path_hash -> subtree mesh indices
    let mut hash_to_meshes: HashMap<u32, Vec<usize>> = HashMap::new();
    for (&h, nodes) in &vm.hierarchy {
        let mut ms = Vec::new();
        for hn in nodes {
            collect_subtree_meshes_by_tf(
                hn.transform_id,
                transforms,
                go_to_mesh_indices,
                &mut ms,
                0,
            );
        }
        if !ms.is_empty() {
            hash_to_meshes.insert(h, ms);
        }
    }

    // Reuse vrca-local-analyzer v3 engine to auto-detect & unlock password/gate sinks IN MEMORY for 3D preview
    let (v3_sinks, _v3_cands) = analyze_v3_as_sinks_and_candidates(vm);
    let mut unlock_map: HashMap<(i64, usize), usize> = HashMap::new();
    let mut unlocked_param_overrides: HashMap<String, f32> = HashMap::new();
    for sink in &v3_sinks {
        unlock_map.insert((sink.controller_path_id, sink.machine_index), sink.unlock_state);
        if let Some(ctrl) = vm.controllers.iter().find(|c| c.path_id == sink.controller_path_id) {
            if let Some(mach) = ctrl.machines.get(sink.machine_index) {
                if let Some(ust) = mach.states.get(sink.unlock_state) {
                    for op in &ust.driver_ops {
                        if op.op_type == 0 && !op.dest_name.is_empty() {
                            unlocked_param_overrides.insert(op.dest_name.clone(), op.value);
                        }
                    }
                }
            }
        }
    }
    let unlocked_sinks_count = unlock_map.len();
    for p in &mut params {
        if let Some(&ov) = unlocked_param_overrides.get(&p.name) {
            p.default_value = ov;
        }
    }
    for (pname, val) in &unlocked_param_overrides {
        if !known_params.contains(pname) {
            params.push(WheelParamPayload {
                name: pname.clone(),
                value_type: 1,
                default_value: *val,
            });
        }
    }

    // Compile ALL playable FX/Action/Gesture/Additive layers that drive GameObject m_IsActive, m_Enabled, m_LocalScale, or driver_ops
    let mut fx_layers: Vec<FxLayerPayload> = Vec::new();
    for ctrl in &vm.controllers {
        if !ctrl.is_active_playable {
            continue;
        }
        for mach in &ctrl.machines {
            let mut has_any_effect = false;
            let mut states_out = Vec::with_capacity(mach.states.len());
            for st in &mach.states {
                let mut writes_map: HashMap<usize, bool> = HashMap::new();
                let mut explicit_active: HashSet<usize> = HashSet::new();
                // Group anim_writes by clip_path_id for BlendTree clip mapping
                let mut clip_writes_by_idx: HashMap<usize, HashMap<usize, bool>> = HashMap::new();
                for aw in &st.anim_writes {
                    let is_active_attr = aw.attribute_name == "m_IsActive" || aw.attribute_name == "m_Enabled";
                    let is_scale_attr = aw.attribute_name == "m_LocalScale";
                    if !is_active_attr && !is_scale_attr {
                        continue;
                    }
                    let Some(ms) = hash_to_meshes.get(&aw.path_hash) else {
                        continue;
                    };
                    let val = if is_scale_attr {
                        aw.last_value.abs() > 0.01
                    } else {
                        aw.last_value >= 0.5
                    };
                    if st.blend_reads.is_empty() {
                        for &mi in ms {
                            if is_active_attr {
                                explicit_active.insert(mi);
                                writes_map.insert(mi, val);
                            } else if !explicit_active.contains(&mi) && !val {
                                writes_map.insert(mi, false);
                            }
                        }
                    } else {
                        let cidx = st
                            .clip_indices
                            .iter()
                            .position(|&ci| ci as i64 == aw.clip_path_id)
                            .unwrap_or(0);
                        let entry = clip_writes_by_idx.entry(cidx).or_default();
                        for &mi in ms {
                            if is_active_attr || !val {
                                entry.insert(mi, val);
                            }
                        }
                    }
                    has_any_effect = true;
                }

                let mut blend_writes: Vec<FxBlendWritePayload> = Vec::new();
                if !st.blend_reads.is_empty() {
                    for br in &st.blend_reads {
                        if br.param_name.is_empty() {
                            continue;
                        }
                        // Find writes matching br.clip_index
                        if let Some(wm) = clip_writes_by_idx.get(&br.clip_index) {
                            if !wm.is_empty() {
                                let mut wv: Vec<(usize, bool)> = wm.iter().map(|(&k, &v)| (k, v)).collect();
                                wv.sort_by_key(|(mi, _)| *mi);
                                blend_writes.push(FxBlendWritePayload {
                                    param: br.param_name.clone(),
                                    threshold: br.threshold,
                                    writes: wv,
                                });
                            }
                        }
                    }
                }

                let driver_ops: Vec<FxDriverOpPayload> = st
                    .driver_ops
                    .iter()
                    .filter(|op| !op.dest_name.is_empty())
                    .map(|op| FxDriverOpPayload {
                        dest: op.dest_name.clone(),
                        op_type: op.op_type,
                        value: op.value,
                    })
                    .collect();
                if !driver_ops.is_empty() {
                    has_any_effect = true;
                }

                let mut active_writes: Vec<(usize, bool)> = writes_map.into_iter().collect();
                active_writes.sort_by_key(|(mi, _)| *mi);
                let transitions: Vec<FxTransPayload> = st
                    .transitions
                    .iter()
                    .filter_map(|tr| {
                        let dest = if let Some(d) = tr.dest_state {
                            d
                        } else if tr.is_exit {
                            mach.default_state
                        } else {
                            return None;
                        };
                        let conds: Vec<FxCondPayload> = tr
                            .conditions
                            .iter()
                            .filter(|c| !c.param_name.is_empty())
                            .map(|c| FxCondPayload {
                                param: c.param_name.clone(),
                                mode: c.mode,
                                threshold: c.threshold,
                            })
                            .collect();
                        Some(FxTransPayload { dest, conds })
                    })
                    .collect();
                states_out.push(FxStatePayload {
                    active_writes,
                    transitions,
                    driver_ops,
                    blend_writes,
                });
            }
            if !has_any_effect {
                continue;
            }
            let any_transitions: Vec<FxTransPayload> = mach
                .any_transitions
                .iter()
                .filter_map(|tr| {
                    let dest = if let Some(d) = tr.dest_state {
                        d
                    } else if tr.is_exit {
                        mach.default_state
                    } else {
                        return None;
                    };
                    let conds: Vec<FxCondPayload> = tr
                        .conditions
                        .iter()
                        .filter(|c| !c.param_name.is_empty())
                        .map(|c| FxCondPayload {
                            param: c.param_name.clone(),
                            mode: c.mode,
                            threshold: c.threshold,
                        })
                        .collect();
                    if conds.is_empty() {
                        return None;
                    }
                    Some(FxTransPayload { dest, conds })
                })
                .collect();
            let effective_default = unlock_map
                .get(&(ctrl.path_id, mach.machine_index))
                .copied()
                .unwrap_or(mach.default_state);
            fx_layers.push(FxLayerPayload {
                name: mach.layer_name.clone(),
                default_state: effective_default,
                states: states_out,
                any_transitions,
            });
        }
    }

    Some(WheelPayload {
        root_menu_id: root_menu_id.to_string(),
        menus,
        params,
        fx_layers,
        unlocked_sinks_count,
    })
}

fn unwrap_array(v: &TtValue) -> Option<&[TtValue]> {
    match v {
        TtValue::Array(a) => Some(a.as_slice()),
        TtValue::Object(_) => v.get("Array").and_then(|x| x.as_array()),
        _ => None,
    }
}

fn read_pptr_id(v: Option<&TtValue>) -> i64 {
    v.and_then(|o| o.get("m_PathID"))
        .and_then(|x| x.as_i64())
        .unwrap_or(0)
}

fn read_pptr_list(v: Option<&TtValue>) -> Vec<i64> {
    let mut out = Vec::new();
    if let Some(arr) = v.and_then(unwrap_array) {
        for item in arr {
            out.push(read_pptr_id(Some(item)));
        }
    }
    out
}

fn read_vec3(v: Option<&TtValue>, def: [f32; 3]) -> [f32; 3] {
    let Some(o) = v else { return def; };
    [
        o.get("x").and_then(|x| x.as_f64()).unwrap_or(def[0] as f64) as f32,
        o.get("y").and_then(|x| x.as_f64()).unwrap_or(def[1] as f64) as f32,
        o.get("z").and_then(|x| x.as_f64()).unwrap_or(def[2] as f64) as f32,
    ]
}

fn read_quat(v: Option<&TtValue>) -> [f32; 4] {
    let Some(o) = v else { return [0.0, 0.0, 0.0, 1.0]; };
    [
        o.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
        o.get("y").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
        o.get("z").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
        o.get("w").and_then(|x| x.as_f64()).unwrap_or(1.0) as f32,
    ]
}

fn mat4_identity() -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]
}

fn is_identity_mat(m: &[f32; 16]) -> bool {
    let id = mat4_identity();
    m.iter().zip(id.iter()).all(|(a, b)| (a - b).abs() < 1e-5)
}

fn trs_mat4(pos: [f32; 3], q: [f32; 4], scale: [f32; 3]) -> [f32; 16] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;

    let (sx, sy, sz) = (scale[0], scale[1], scale[2]);
    // Column-major 4x4
    [
        (1.0 - 2.0 * (yy + zz)) * sx,
        (2.0 * (xy + wz)) * sx,
        (2.0 * (xz - wy)) * sx,
        0.0,
        (2.0 * (xy - wz)) * sy,
        (1.0 - 2.0 * (xx + zz)) * sy,
        (2.0 * (yz + wx)) * sy,
        0.0,
        (2.0 * (xz + wy)) * sz,
        (2.0 * (yz - wx)) * sz,
        (1.0 - 2.0 * (xx + yy)) * sz,
        0.0,
        pos[0],
        pos[1],
        pos[2],
        1.0,
    ]
}

fn mat4_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            out[c * 4 + r] = a[r] * b[c * 4]
                + a[4 + r] * b[c * 4 + 1]
                + a[8 + r] * b[c * 4 + 2]
                + a[12 + r] * b[c * 4 + 3];
        }
    }
    out
}

fn transform_point(m: &[f32; 16], x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    (
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    )
}

fn transform_normal(m: &[f32; 16], x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    let nx = m[0] * x + m[4] * y + m[8] * z;
    let ny = m[1] * x + m[5] * y + m[9] * z;
    let nz = m[2] * x + m[6] * y + m[10] * z;
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    if len > 1e-6 {
        (nx / len, ny / len, nz / len)
    } else {
        (0.0, 1.0, 0.0)
    }
}

fn compute_world_transform(
    tf_id: i64,
    transforms: &HashMap<i64, TransformData>,
    go_active: &HashMap<i64, bool>,
    world_mats: &mut HashMap<i64, [f32; 16]>,
    active_map: &mut HashMap<i64, bool>,
    depth: usize,
) -> ([f32; 16], bool) {
    if let (Some(&m), Some(&a)) = (world_mats.get(&tf_id), active_map.get(&tf_id)) {
        return (m, a);
    }
    if depth > 64 {
        return (mat4_identity(), true);
    }
    let Some(td) = transforms.get(&tf_id) else {
        return (mat4_identity(), true);
    };
    let local = trs_mat4(td.pos, td.rot, td.scale);
    let self_active = go_active.get(&td.go_id).copied().unwrap_or(true);
    let (mat, act) = if td.parent_tf_id != 0 && transforms.contains_key(&td.parent_tf_id) {
        let (pm, pa) = compute_world_transform(
            td.parent_tf_id,
            transforms,
            go_active,
            world_mats,
            active_map,
            depth + 1,
        );
        (mat4_mul(&pm, &local), pa && self_active)
    } else {
        (local, self_active)
    };
    world_mats.insert(tf_id, mat);
    active_map.insert(tf_id, act);
    (mat, act)
}

fn f32_slice_as_bytes(slice: &[f32]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, slice.len() * 4) }
}

fn u32_slice_as_bytes(slice: &[u32]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, slice.len() * 4) }
}
