//! Bakes the synthetic planet from tools/synth_planet.py into a bevy_terrain dataset.
//! Usage: preprocess_demo SRC_DIR TERRAIN_DIR LOD_COUNT
use bevy_terrain::prelude::*;
use bevy_terrain_preprocess::prelude::*;
use gdal::raster::GdalDataType;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (src, dst, lods) = (&args[1], &args[2], args[3].parse::<u32>().unwrap());

    let height = Cli {
        src_path: vec![format!("{src}/height.tif").into()],
        terrain_path: dst.into(),
        temp_path: None,
        overwrite: true,
        no_data: PreprocessNoData::Source,
        data_type: PreprocessDataType::DataType(GdalDataType::Float32),
        fill_radius: 0.0,
        create_mask: false,
        lod_count: Some(lods),
        attachment_label: AttachmentLabel::Height,
        texture_size: 512,
        border_size: 4,
        mip_level_count: 4,
        format: AttachmentFormat::R32F,
    };
    let (dataset, mut context) = PreprocessContext::from_cli(height).unwrap();
    preprocess(dataset, &mut context);

    let albedo = Cli {
        src_path: vec![format!("{src}/albedo.tif").into()],
        terrain_path: dst.into(),
        temp_path: None,
        overwrite: true,
        no_data: PreprocessNoData::NoData(0.0),
        data_type: PreprocessDataType::DataType(GdalDataType::UInt8),
        fill_radius: 0.0,
        create_mask: false,
        lod_count: Some(lods),
        attachment_label: AttachmentLabel::Custom("albedo".to_string()),
        texture_size: 512,
        border_size: 2,
        mip_level_count: 4,
        format: AttachmentFormat::Rgb8U,
    };
    let (dataset, mut context) = PreprocessContext::from_cli(albedo).unwrap();
    preprocess(dataset, &mut context);
}
