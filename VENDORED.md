# bevy_terrain (vendored)

Copy of https://github.com/kurtkuehnert/bevy_terrain, branch `development`, commit
`b0af8d5e6aabc62e9c524f9918281a24f3e1eb32` (2025-04-29): `src/`, `preprocess/src/`, the licences and the README.
Licence MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE), author Kurt Kühnert.

Why vendored: at that commit `Cargo.toml` takes `bevy_common_assets` from the fork
`kurtkuehnert/bevy_common_assets` (branch `bevy-0.16`), which no longer exists, so the crate cannot be
fetched as a git dependency.

Changes against upstream (only in the manifests):
- `bevy_common_assets` comes from crates.io, version 0.13 (the release for Bevy 0.16).
- `big_space` comes from crates.io, version 0.10 (upstream release of the `bushrat011899/big_space` `no_std` fork used at b0af8d5; the fork does not build on Bevy 0.16.1).
- Workspace and `[[example]]` entries removed; `preprocess/` is its own workspace so the engine build does not need GDAL.
- Added `preprocess/examples/preprocess_demo.rs` for the synthetic demo planet.

Later phases rewrite parts of it here (own loader in F1, ENG-12); keep this list current.

Phase 1 changes (ENG-12, own loader), in `src/`:
- `TileAtlas` no longer requires `DefaultLoader`; `spawn.rs` inserts it only when `TerrainSettings::default_loader` (new field, `true` by default) is set. The engine sets it to `false` for baked terrains and loads tiles with `src/pack_loader.rs`.
- `TileAtlas::to_load` and `TileAtlas::tile_loaded` are `pub`, and `AttachmentTile` (fields now `pub`) and `AttachmentData` are exported from `terrain_data`, so a loader outside the crate can pop requests and hand back data.
- New `AttachmentFormat::Rgba8ULinear` (`Rgba8Unorm`, same mip shader as `Rgba8U`) for data layers like Surface A, which must not go through sRGB.
- `TileAtlas::get_best_tile`: a tile missing from the dataset falls back to its closest loaded ancestor instead of rendering nothing (a regional bake only holds the region's tiles; outside it the LOD 0 faces and coarser ancestors show).
