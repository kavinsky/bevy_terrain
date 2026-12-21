//! Vendoring change: replaces `bevy_common_assets::ron::RonAssetPlugin` (the fork it came from is gone).
use bevy::asset::{io::Reader, Asset, AssetApp, AssetLoader, LoadContext};
use bevy::prelude::*;
use std::marker::PhantomData;

pub struct RonAssetPlugin<A> {
    extensions: &'static [&'static str],
    _marker: PhantomData<A>,
}

impl<A> RonAssetPlugin<A> {
    pub fn new(extensions: &'static [&'static str]) -> Self {
        Self { extensions, _marker: PhantomData }
    }
}

impl<A> Plugin for RonAssetPlugin<A>
where
    for<'de> A: serde::Deserialize<'de> + Asset,
{
    fn build(&self, app: &mut App) {
        app.init_asset::<A>().register_asset_loader(RonAssetLoader::<A> {
            extensions: self.extensions,
            _marker: PhantomData,
        });
    }
}

#[derive(TypePath)]
struct RonAssetLoader<A> {
    extensions: &'static [&'static str],
    _marker: PhantomData<A>,
}

impl<A> AssetLoader for RonAssetLoader<A>
where
    for<'de> A: serde::Deserialize<'de> + Asset,
{
    type Asset = A;
    type Settings = ();
    type Error = Box<dyn std::error::Error + Send + Sync>;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<A, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(ron::de::from_bytes::<A>(&bytes)?)
    }

    fn extensions(&self) -> &[&str] {
        self.extensions
    }
}
