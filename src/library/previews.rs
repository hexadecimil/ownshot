//! Smaller copies made with ffmpeg: previews (a scaled JPEG of an image, or the first frame of a
//! video) and fitted images, the copy sent to providers that see no more than a given size.

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

use anyhow::{Result, bail};

use crate::{
    app::App,
    library::{assets::Asset, media::{self, Tool}},
};

const WIDTH: u32 = 512;

pub fn path(assets_dir: &Path, id: &str) -> PathBuf {
    assets_dir.join("previews").join(format!("{id}.jpg"))
}

/// Makes the preview when missing. Returns None for audio and other files, and when ffmpeg is
/// not installed (`FFMPEG` in config.toml [env] points to it when it is not on PATH).
pub async fn ensure(app: &App, asset: &Asset) -> Result<Option<PathBuf>> {
    let out = path(&app.assets_dir, &asset.id);
    if out.exists() {
        return Ok(Some(out));
    }
    let visual = asset.mime.as_deref().is_some_and(|m| m.starts_with("image/") || m.starts_with("video/"));
    if !visual {
        return Ok(None);
    }
    tokio::fs::create_dir_all(out.parent().unwrap_or(&app.assets_dir)).await?;
    let tmp = out.with_extension("part.jpg");
    let scale = format!("scale='min({WIDTH},iw)':-2");
    let args = ["-v", "error", "-nostdin", "-y", "-i", &asset.path, "-frames:v", "1", "-vf", &scale, "-q:v", "4"].map(OsStr::new);
    let Some(output) = media::run(app, Tool::Ffmpeg, args.into_iter().chain([tmp.as_os_str()])).await? else { return Ok(None) };
    if !output.status.success() {
        let _ = tokio::fs::remove_file(&tmp).await;
        bail!("ffmpeg could not make a preview of {}: {}", asset.path, String::from_utf8_lossy(&output.stderr).trim());
    }
    tokio::fs::rename(&tmp, &out).await?;
    Ok(Some(out))
}

/// The image scaled down to fit `max_side` pixels, as JPEG (PNG when it may be transparent), made
/// once and kept under `assets/fitted/`. None when the asset is not an image, already fits, has no
/// known size, or ffmpeg is not installed.
pub async fn fitted(app: &App, asset: &Asset, max_side: u32) -> Result<Option<(PathBuf, &'static str)>> {
    let Some(mime) = asset.mime.as_deref().filter(|m| m.starts_with("image/")) else { return Ok(None) };
    let (Some(w), Some(h)) = (asset.width, asset.height) else { return Ok(None) };
    if w.max(h) <= i64::from(max_side) {
        return Ok(None);
    }
    let alpha = mime != "image/jpeg" && has_alpha(app, Path::new(&asset.path)).await?;
    let (ext, out_mime) = if alpha { ("png", "image/png") } else { ("jpg", "image/jpeg") };
    let out = app.assets_dir.join("fitted").join(format!("{}-{max_side}.{ext}", asset.id));
    if out.exists() {
        return Ok(Some((out, out_mime)));
    }
    tokio::fs::create_dir_all(out.parent().unwrap_or(&app.assets_dir)).await?;
    let tmp = out.with_extension(format!("{}.part.{ext}", uuid::Uuid::new_v4()));
    let scale = format!("scale='min({max_side},iw)':'min({max_side},ih)':force_original_aspect_ratio=decrease");
    let args = ["-v", "error", "-nostdin", "-y", "-i", &asset.path, "-frames:v", "1", "-vf", &scale, "-q:v", "2"].map(OsStr::new);
    let Some(output) = media::run(app, Tool::Ffmpeg, args.into_iter().chain([tmp.as_os_str()])).await? else { return Ok(None) };
    if !output.status.success() {
        let _ = tokio::fs::remove_file(&tmp).await;
        bail!("ffmpeg could not scale {}: {}", asset.path, String::from_utf8_lossy(&output.stderr).trim());
    }
    tokio::fs::rename(&tmp, &out).await?;
    Ok(Some((out, out_mime)))
}

/// Removes every fitted copy of an asset.
pub fn remove_fitted(assets_dir: &Path, id: &str) {
    let Ok(entries) = std::fs::read_dir(assets_dir.join("fitted")) else { return };
    let prefix = format!("{id}-");
    for entry in entries.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&prefix)) {
        let _ = std::fs::remove_file(entry.path());
    }
}

/// Whether the image's pixel format can carry transparency (palette images included).
async fn has_alpha(app: &App, path: &Path) -> Result<bool> {
    let args = ["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=pix_fmt", "-of", "csv=p=0"].map(OsStr::new);
    let Some(out) = media::run(app, Tool::Ffprobe, args.into_iter().chain([path.as_os_str()])).await? else { return Ok(false) };
    let pix_fmt = String::from_utf8_lossy(&out.stdout);
    let pix_fmt = pix_fmt.trim();
    Ok(pix_fmt == "pal8" || pix_fmt.starts_with("ya") || ["rgba", "bgra", "argb", "abgr", "gbrap", "yuva"].iter().any(|f| pix_fmt.contains(f)))
}

/// Best effort: a missing preview never fails storing or reading an asset.
pub async fn attach(app: &App, mut asset: Asset) -> Asset {
    let made = ensure(app, &asset).await;
    set(&mut asset, made);
    asset
}

pub fn set(asset: &mut Asset, made: Result<Option<PathBuf>>) {
    match made {
        Ok(p) => asset.preview = p.map(|p| p.to_string_lossy().into_owned()),
        Err(e) => tracing::warn!(asset = %asset.id, "{e:#}"),
    }
}
