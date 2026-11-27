use std::{fs, path::PathBuf, sync::Arc};

use rs_svg::{
    IconGlyphVariant, IconLayerData, IconPackBuildCfg, IconPackRuntime,
    build_icon_pack_from_manifest_bytes,
};

const ASSET_MANIFEST: &str = include_str!("../assets/icon_manifest.json");

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
}

fn assert_golden(name: &str, actual: &str) {
    let path = golden_path(name);
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        fs::create_dir_all(path.parent().expect("golden parent should exist"))
            .expect("golden directory should build");
        fs::write(&path, actual).expect("golden should write");
    }
    let expected = fs::read_to_string(&path).expect("golden should exist");
    assert_eq!(actual, expected, "golden mismatch for {name}");
}

#[test]
fn icon_pack_asset_manifest_golden_matches() {
    let artifact =
        build_icon_pack_from_manifest_bytes(ASSET_MANIFEST.as_bytes(), IconPackBuildCfg::default())
            .expect("asset manifest pack should build");
    let pack_bytes = artifact.bytes.len();
    let mut runtime = IconPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes))
        .expect("runtime should build");

    let account_book = runtime
        .resolve_glyph("account-book", IconGlyphVariant::Outlined)
        .expect("account-book outlined should resolve");
    let orbit = runtime
        .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
        .expect("orbit loader should resolve");

    let account_book_layer_kind = match &account_book.layers[0].data {
        IconLayerData::Paths(paths) => format!("paths:{}", paths.len()),
        IconLayerData::Nodes(nodes) => format!("nodes:{}", nodes.len()),
    };
    let orbit_layer_kind = match &orbit.layers[0].data {
        IconLayerData::Paths(paths) => format!("paths:{}", paths.len()),
        IconLayerData::Nodes(nodes) => format!("nodes:{}", nodes.len()),
    };

    let actual = format!(
        "\
icon_count={icon_count}
block_count={block_count}
lookup_len={lookup_len}
block_len={block_len}
pack_bytes={pack_bytes}
account_book_variant={account_book_variant}
account_book_view_box={account_book_view_box:?}
account_book_layer0={account_book_layer_kind}
orbit_variant={orbit_variant}
orbit_view_box={orbit_view_box:?}
orbit_width={orbit_width:?}
orbit_height={orbit_height:?}
orbit_svg_attrs={orbit_svg_attrs}
orbit_layer0={orbit_layer_kind}
",
        icon_count = artifact.header.icon_count,
        block_count = artifact.header.block_count,
        lookup_len = artifact.lookup_len,
        block_len = artifact.block_len,
        pack_bytes = pack_bytes,
        account_book_variant = account_book.variant.as_str(),
        account_book_view_box = account_book.view_box,
        account_book_layer_kind = account_book_layer_kind,
        orbit_variant = orbit.variant.as_str(),
        orbit_view_box = orbit.view_box,
        orbit_width = orbit.width,
        orbit_height = orbit.height,
        orbit_svg_attrs = orbit.svg_attrs.len(),
        orbit_layer_kind = orbit_layer_kind,
    );

    assert_golden("icon_pack/asset_manifest_surface.txt", &actual);
}
