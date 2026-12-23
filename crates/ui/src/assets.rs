use gpui_kit::{AssetSource, Result, SharedString, assets::Assets};
use rust_embed::RustEmbed;
use std::borrow::Cow;

#[derive(RustEmbed)]
#[folder = "assets"]
pub struct AppAssets;

impl AssetSource for AppAssets {
  fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
    Self::get(path).map_or_else(|| Assets.load(path), |file| Ok(Some(file.data)))
  }

  fn list(&self, path: &str) -> Result<Vec<SharedString>> {
    let mut files = Assets.list(path)?;
    files.extend(Self::iter().filter(|file| file.starts_with(path)).map(SharedString::from));
    Ok(files)
  }
}
