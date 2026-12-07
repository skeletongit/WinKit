#[path = "src/icon.rs"]
mod icon;

use embed_manifest::{embed_manifest, manifest::ExecutionLevel, new_manifest};
use std::path::PathBuf;

fn ico(sizes: &[u32]) -> Vec<u8> {
    let mut head = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut body = vec![];
    for &s in sizes {
        let mut img = vec![];
        for v in [40u32, s, s * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            img.extend_from_slice(&v.to_le_bytes());
        }
        let px = icon::rgba(s);
        for row in px.chunks((s * 4) as usize).rev() {
            for p in row.chunks(4) {
                img.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
            }
        }
        img.resize(img.len() + (s.div_ceil(32) * 4 * s) as usize, 0);
        let offset = 6 + 16 * sizes.len() + body.len();
        head.extend_from_slice(&[s as u8, s as u8, 0, 0, 1, 0, 32, 0]);
        head.extend_from_slice(&(img.len() as u32).to_le_bytes());
        head.extend_from_slice(&(offset as u32).to_le_bytes());
        body.extend(img);
    }
    head.extend(body);
    head
}

fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest(new_manifest("WinKit").requested_execution_level(ExecutionLevel::RequireAdministrator)).unwrap();
        let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
        std::fs::write(out.join("winkit.ico"), ico(&[16, 32, 48, 256])).unwrap();
        let ico_path = out.join("winkit.ico").display().to_string().replace('\\', "/");
        std::fs::write(out.join("winkit.rc"), format!("1 ICON \"{ico_path}\"\n")).unwrap();
        embed_resource::compile(out.join("winkit.rc"), embed_resource::NONE).manifest_optional().unwrap();
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");
}
