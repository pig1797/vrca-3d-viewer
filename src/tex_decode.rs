pub fn texture_format_name(fmt: i32) -> &'static str {
    match fmt {
        1 => "Alpha8",
        2 => "ARGB4444",
        3 => "RGB24",
        4 => "RGBA32",
        5 => "ARGB32",
        7 => "RGB565",
        10 => "DXT1",
        12 => "DXT5",
        13 => "RGBA4444",
        14 => "BGRA32",
        25 => "BC7",
        26 => "BC4",
        27 => "BC5",
        28 => "DXT1Crunched",
        29 => "DXT5Crunched",
        34 => "ETC_RGB4",
        45 => "ETC2_RGB",
        46 => "ETC2_RGBA1",
        47 => "ETC2_RGBA8",
        48..=59 => "ASTC",
        63 => "R8",
        64 => "ETC_RGB4Crunched",
        65 => "ETC2_RGBA8Crunched",
        _ => "Other",
    }
}

pub fn estimate_vram_bytes(w: usize, h: usize, fmt: i32, has_mips: bool) -> u64 {
    let pixels = (w as u64).saturating_mul(h as u64);
    let base = match fmt {
        10 | 26 | 28 | 34 | 45 | 46 | 64 => pixels / 2,
        12 | 25 | 27 | 29 | 47 | 65 | 48..=59 => pixels,
        1 | 63 => pixels,
        2 | 7 | 13 => pixels * 2,
        3 => pixels * 3,
        _ => pixels * 4,
    };
    if has_mips { base + base / 3 } else { base }
}
pub fn decode_unity_texture_to_rgba(raw: &[u8], w: usize, h: usize, fmt: i32) -> Option<Vec<u8>> {
    let pixel_count = w.checked_mul(h)?;

    let bgra_u32_to_topdown_rgba = |buf: &[u32]| -> Vec<u8> {
        let mut out = vec![0u8; pixel_count * 4];
        for y in 0..h {
            let src_row = (h - 1 - y) * w;
            let dst_row = y * w * 4;
            for x in 0..w {
                let [b, g, r, a] = buf[src_row + x].to_le_bytes();
                let o = dst_row + x * 4;
                out[o] = r;
                out[o + 1] = g;
                out[o + 2] = b;
                out[o + 3] = a;
            }
        }
        out
    };

    match fmt {

        1 | 63 => {
            if raw.len() < pixel_count {
                return None;
            }
            let mut out = vec![0u8; pixel_count * 4];
            for y in 0..h {
                let src_row = (h - 1 - y) * w;
                let dst_row = y * w * 4;
                for x in 0..w {
                    let v = raw[src_row + x];
                    let o = dst_row + x * 4;
                    if fmt == 1 {
                        out[o] = 255;
                        out[o + 1] = 255;
                        out[o + 2] = 255;
                        out[o + 3] = v;
                    } else {
                        out[o] = v;
                        out[o + 1] = v;
                        out[o + 2] = v;
                        out[o + 3] = 255;
                    }
                }
            }
            Some(out)
        }

        3 => {
            if raw.len() < pixel_count * 3 {
                return None;
            }
            let mut out = vec![0u8; pixel_count * 4];
            for y in 0..h {
                let src_row = (h - 1 - y) * w * 3;
                let dst_row = y * w * 4;
                for x in 0..w {
                    let si = src_row + x * 3;
                    let di = dst_row + x * 4;
                    out[di] = raw[si];
                    out[di + 1] = raw[si + 1];
                    out[di + 2] = raw[si + 2];
                    out[di + 3] = 255;
                }
            }
            Some(out)
        }

        4 => {
            if raw.len() < pixel_count * 4 {
                return None;
            }
            let mut out = vec![0u8; pixel_count * 4];
            for y in 0..h {
                let src_row = (h - 1 - y) * w * 4;
                let dst_row = y * w * 4;
                out[dst_row..dst_row + w * 4].copy_from_slice(&raw[src_row..src_row + w * 4]);
            }
            Some(out)
        }

        5 => {
            if raw.len() < pixel_count * 4 {
                return None;
            }
            let mut out = vec![0u8; pixel_count * 4];
            for y in 0..h {
                let src_row = (h - 1 - y) * w * 4;
                let dst_row = y * w * 4;
                for x in 0..w {
                    let si = src_row + x * 4;
                    let di = dst_row + x * 4;
                    out[di] = raw[si + 1];
                    out[di + 1] = raw[si + 2];
                    out[di + 2] = raw[si + 3];
                    out[di + 3] = raw[si];
                }
            }
            Some(out)
        }

        7 => {
            if raw.len() < pixel_count * 2 {
                return None;
            }
            let mut out = vec![0u8; pixel_count * 4];
            for y in 0..h {
                let src_row = (h - 1 - y) * w * 2;
                let dst_row = y * w * 4;
                for x in 0..w {
                    let si = src_row + x * 2;
                    let v = u16::from_le_bytes([raw[si], raw[si + 1]]);
                    let r = ((v >> 11) & 0x1F) as u8;
                    let g = ((v >> 5) & 0x3F) as u8;
                    let b = (v & 0x1F) as u8;
                    let di = dst_row + x * 4;
                    out[di] = (r << 3) | (r >> 2);
                    out[di + 1] = (g << 2) | (g >> 4);
                    out[di + 2] = (b << 3) | (b >> 2);
                    out[di + 3] = 255;
                }
            }
            Some(out)
        }

        14 => {
            if raw.len() < pixel_count * 4 {
                return None;
            }
            let mut out = vec![0u8; pixel_count * 4];
            for y in 0..h {
                let src_row = (h - 1 - y) * w * 4;
                let dst_row = y * w * 4;
                for x in 0..w {
                    let si = src_row + x * 4;
                    let di = dst_row + x * 4;
                    out[di] = raw[si + 2];
                    out[di + 1] = raw[si + 1];
                    out[di + 2] = raw[si];
                    out[di + 3] = raw[si + 3];
                }
            }
            Some(out)
        }

        2 | 13 => {
            if raw.len() < pixel_count * 2 {
                return None;
            }
            let mut out = vec![0u8; pixel_count * 4];
            for y in 0..h {
                let src_row = (h - 1 - y) * w * 2;
                let dst_row = y * w * 4;
                for x in 0..w {
                    let si = src_row + x * 2;
                    let v = u16::from_le_bytes([raw[si], raw[si + 1]]);
                    let di = dst_row + x * 4;
                    if fmt == 13 {
                        let r = ((v >> 12) & 0xF) as u8;
                        let g = ((v >> 8) & 0xF) as u8;
                        let b = ((v >> 4) & 0xF) as u8;
                        let a = (v & 0xF) as u8;
                        out[di] = r * 17;
                        out[di + 1] = g * 17;
                        out[di + 2] = b * 17;
                        out[di + 3] = a * 17;
                    } else {
                        let a = ((v >> 12) & 0xF) as u8;
                        let r = ((v >> 8) & 0xF) as u8;
                        let g = ((v >> 4) & 0xF) as u8;
                        let b = (v & 0xF) as u8;
                        out[di] = r * 17;
                        out[di + 1] = g * 17;
                        out[di + 2] = b * 17;
                        out[di + 3] = a * 17;
                    }
                }
            }
            Some(out)
        }

        10 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_bc1(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }

        12 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_bc3(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }

        25 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_bc7(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }

        26 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_bc4(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }

        27 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_bc5(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }

        28 | 29 | 64 | 65 => {
            let mut buf = vec![0u32; pixel_count];
            if texture2ddecoder::decode_unity_crunch(raw, w, h, &mut buf).is_err() {
                texture2ddecoder::decode_crunch(raw, w, h, &mut buf).ok()?;
            }
            Some(bgra_u32_to_topdown_rgba(&buf))
        }

        34 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_etc1(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }
        45 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_etc2_rgb(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }
        46 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_etc2_rgba1(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }
        47 => {
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_etc2_rgba8(raw, w, h, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }

        48..=54 => {
            let block = match fmt {
                48 => 4,
                49 => 5,
                50 => 6,
                51 => 8,
                52 => 10,
                _ => 12,
            };
            let mut buf = vec![0u32; pixel_count];
            texture2ddecoder::decode_astc(raw, w, h, block, block, &mut buf).ok()?;
            Some(bgra_u32_to_topdown_rgba(&buf))
        }
        _ => None,
    }
}

pub fn downsample_rgba(src: &[u8], w: usize, h: usize, max_dim: usize) -> (usize, usize, Vec<u8>) {
    if w <= max_dim && h <= max_dim {
        return (w, h, src.to_vec());
    }
    let scale = (max_dim as f64) / (w.max(h) as f64);
    let tw = ((w as f64 * scale).round() as usize).max(1);
    let th = ((h as f64 * scale).round() as usize).max(1);
    let mut dst = vec![0u8; tw * th * 4];

    for ty in 0..th {
        let y0 = (ty * h) / th;
        let y1 = (((ty + 1) * h) / th).max(y0 + 1).min(h);
        for tx in 0..tw {
            let x0 = (tx * w) / tw;
            let x1 = (((tx + 1) * w) / tw).max(x0 + 1).min(w);
            let mut sr = 0u64;
            let mut sg = 0u64;
            let mut sb = 0u64;
            let mut sa = 0u64;
            let mut cnt = 0u64;
            for sy in y0..y1 {
                let row = sy * w * 4;
                for sx in x0..x1 {
                    let i = row + sx * 4;
                    let a = src[i + 3] as u64;
                    sr += src[i] as u64 * a;
                    sg += src[i + 1] as u64 * a;
                    sb += src[i + 2] as u64 * a;
                    sa += a;
                    cnt += 1;
                }
            }
            let di = (ty * tw + tx) * 4;
            if sa > 0 {
                dst[di] = (sr / sa).min(255) as u8;
                dst[di + 1] = (sg / sa).min(255) as u8;
                dst[di + 2] = (sb / sa).min(255) as u8;
                dst[di + 3] = (sa / cnt).min(255) as u8;
            }
        }
    }
    (tw, th, dst)
}

pub fn encode_rgba_png(rgba: &[u8], w: usize, h: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(w * h);
    {
        let mut enc = png::Encoder::new(&mut out, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(out)
}

