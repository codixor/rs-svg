use std::{
    fs,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use rs_svg::{
    IconGlyphMarkupCfg, IconGlyphVariant, IconLayerData, IconPackBuildCfg, IconPackRuntime,
    IconPackRuntimeCfg, build_icon_pack_from_manifest_bytes, render_packed_icon_markup,
    resolve_builtin_icon_glyph,
};

fn assert_close(left: f32, right: f32) {
    assert!((left - right).abs() < f32::EPSILON);
}

const SAMPLE_MANIFEST: &str = r#"
{
  "version": 1,
  "stats": {
    "iconCount": 2,
    "variantCounts": {
      "outlined": 1,
      "loader": 1
    }
  },
  "icons": [
    {
      "name": "close",
      "variant": "outlined",
      "viewBox": [0, 0, 1024, 1024],
      "layers": [
        {
          "name": "main",
          "paths": [
            {
              "d": "M256 256L768 768M768 256L256 768",
              "stroke": "currentColor",
              "strokeWidth": 64,
              "strokeLinecap": "round",
              "strokeLinejoin": "round",
              "fill": "none"
            }
          ]
        }
      ]
    },
    {
      "name": "orbit-animated",
      "variant": "loader",
      "viewBox": [0, 0, 1024, 1024],
      "width": 256,
      "height": 256,
      "svgAttrs": {
        "fill": "none",
        "role": "img",
        "ariaLabel": "Orbit loader"
      },
      "layers": [
        {
          "name": "track",
          "nodes": [
            {
              "tag": "circle",
              "attrs": {
                "cx": 512,
                "cy": 512,
                "r": 384,
                "stroke": "currentColor",
                "strokeWidth": 64
              }
            }
          ]
        },
        {
          "name": "motion",
          "nodes": [
            {
              "tag": "animateTransform",
              "attrs": {
                "attributeName": "transform",
                "type": "rotate",
                "from": "0 512 512",
                "to": "360 512 512",
                "dur": "1100ms",
                "repeatCount": "indefinite"
              }
            }
          ]
        }
      ]
    }
  ]
}
"#;

const COLLISION_MANIFEST: &str = r#"
{
  "version": 1,
  "stats": {
    "iconCount": 2,
    "variantCounts": {
      "outlined": 2
    }
  },
  "icons": [
    {
      "name": "alpha",
      "variant": "outlined",
      "viewBox": [0, 0, 1024, 1024],
      "layers": [
        {
          "name": "main",
          "paths": [
            {
              "d": "M128 128L896 896",
              "stroke": "currentColor",
              "strokeWidth": 32,
              "fill": "none"
            }
          ]
        }
      ]
    },
    {
      "name": "beta",
      "variant": "outlined",
      "viewBox": [0, 0, 1024, 1024],
      "layers": [
        {
          "name": "main",
          "paths": [
            {
              "d": "M896 128L128 896",
              "stroke": "currentColor",
              "strokeWidth": 32,
              "fill": "none"
            }
          ]
        }
      ]
    }
  ]
}
"#;

const ASSET_MANIFEST: &str = include_str!("../assets/icon_manifest.json");

#[test]
fn icon_pack_roundtrip_resolves_path_and_loader_icons() {
    let artifact = build_icon_pack_from_manifest_bytes(
        SAMPLE_MANIFEST.as_bytes(),
        IconPackBuildCfg::new().with_block_size(1),
    )
    .expect("pack should build");
    let mut runtime = IconPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes))
        .expect("runtime should build");

    let close = runtime
        .resolve_glyph("close", IconGlyphVariant::Outlined)
        .expect("close icon should resolve");
    assert_eq!(close.name, "close");
    assert_eq!(close.variant, IconGlyphVariant::Outlined);
    for (actual, expected) in close.view_box.into_iter().zip([0.0, 0.0, 1024.0, 1024.0]) {
        assert_close(actual, expected);
    }
    match &close.layers[0].data {
        IconLayerData::Paths(paths) => {
            assert_eq!(paths.len(), 1);
            assert!(paths[0].d.contains("M256 256"));
            assert!(paths[0].attrs.iter().any(|attr| attr.name == "strokeWidth"));
        }
        IconLayerData::Nodes(_) => panic!("close icon should decode as paths"),
    }

    let loader = runtime
        .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
        .expect("loader icon should resolve");
    assert_eq!(loader.width, Some(256.0));
    assert_eq!(loader.height, Some(256.0));
    assert!(
        loader
            .svg_attrs
            .iter()
            .any(|attr| attr.name == "ariaLabel" && attr.value == "Orbit loader")
    );
    match &loader.layers[0].data {
        IconLayerData::Nodes(nodes) => {
            assert_eq!(nodes[0].tag, "circle");
        }
        IconLayerData::Paths(_) => panic!("loader icon should decode as nodes"),
    }
}

#[test]
fn packed_icon_markup_normalizes_svg_attrs_and_preserves_loader_nodes() {
    let artifact = build_icon_pack_from_manifest_bytes(
        SAMPLE_MANIFEST.as_bytes(),
        IconPackBuildCfg::new().with_block_size(1),
    )
    .expect("pack should build");
    let mut runtime = IconPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes))
        .expect("runtime should build");

    let close = runtime
        .resolve_glyph("close", IconGlyphVariant::Outlined)
        .expect("close icon should resolve");
    let close_markup = render_packed_icon_markup(&close, IconGlyphMarkupCfg::default());
    assert!(close_markup.contains("<svg"));
    assert!(close_markup.contains("viewBox=\"0 0 1024 1024\""));
    assert!(close_markup.contains("width=\"1em\""));
    assert!(close_markup.contains("height=\"1em\""));
    assert!(close_markup.contains("fill=\"currentColor\""));
    assert!(close_markup.contains("focusable=\"false\""));
    assert!(close_markup.contains("stroke-width=\"64\""));
    assert!(close_markup.contains("stroke-linecap=\"round\""));
    assert!(close_markup.contains("stroke-linejoin=\"round\""));

    let loader = runtime
        .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
        .expect("loader icon should resolve");
    let loader_markup = render_packed_icon_markup(&loader, IconGlyphMarkupCfg::default());
    assert!(loader_markup.contains("aria-label=\"Orbit loader\""));
    assert!(loader_markup.contains("<circle"));
    assert!(loader_markup.contains("<animateTransform"));
    assert!(loader_markup.contains("<animate"));
}

#[test]
fn icon_pack_header_tracks_counts() {
    let artifact = build_icon_pack_from_manifest_bytes(
        SAMPLE_MANIFEST.as_bytes(),
        IconPackBuildCfg::default(),
    )
    .expect("pack should build");
    let runtime = IconPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes))
        .expect("runtime should build");

    let header = runtime.header();
    assert_eq!(header.icon_count, 2);
    assert_eq!(header.block_count, 1);
}

#[test]
fn asset_manifest_builds_real_pack() {
    let artifact =
        build_icon_pack_from_manifest_bytes(ASSET_MANIFEST.as_bytes(), IconPackBuildCfg::default())
            .expect("asset manifest pack should build");
    let runtime = IconPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes))
        .expect("runtime should build");

    let header = runtime.header();
    assert_eq!(header.icon_count, 845);
    assert_eq!(header.block_count, 106);
}

#[test]
fn builtin_icon_runtime_resolves_known_ant_icons() {
    let close = resolve_builtin_icon_glyph("close", IconGlyphVariant::Outlined)
        .expect("builtin close icon should resolve");
    let left = resolve_builtin_icon_glyph("left", IconGlyphVariant::Outlined)
        .expect("builtin left icon should resolve");
    let double_right = resolve_builtin_icon_glyph("double-right", IconGlyphVariant::Outlined)
        .expect("builtin double-right icon should resolve");

    assert_eq!(close.name, "close");
    assert_eq!(left.name, "left");
    assert_eq!(double_right.name, "double-right");
}

#[test]
fn runtime_cache_keeps_decoded_block_hot() {
    let artifact = build_icon_pack_from_manifest_bytes(
        SAMPLE_MANIFEST.as_bytes(),
        IconPackBuildCfg::new().with_block_size(1),
    )
    .expect("pack should build");
    let mut runtime = IconPackRuntime::from_bytes_with_cfg(
        Arc::<[u8]>::from(artifact.bytes),
        IconPackRuntimeCfg::new().with_block_cache_capacity(2),
    )
    .expect("runtime should build");

    assert_eq!(runtime.cached_block_count(), 0);

    let first = runtime
        .resolve_glyph("close", IconGlyphVariant::Outlined)
        .expect("close icon should resolve");
    assert_eq!(first.name, "close");
    assert_eq!(runtime.cached_block_count(), 1);

    let second = runtime
        .resolve_glyph("close", IconGlyphVariant::Outlined)
        .expect("close icon should resolve again");
    assert_eq!(second.name, "close");
    assert_eq!(runtime.cached_block_count(), 1);
}

#[test]
fn collision_bucket_guard_falls_back_to_exact_name_match() {
    const LOOKUP_ENTRY_LEN: usize = 24;
    const HASH_RANGE: std::ops::Range<usize> = 0..8;
    const GUARD_RANGE: std::ops::Range<usize> = 20..24;
    const ICON_ID_RANGE: std::ops::Range<usize> = 8..12;

    let mut artifact = build_icon_pack_from_manifest_bytes(
        COLLISION_MANIFEST.as_bytes(),
        IconPackBuildCfg::default(),
    )
    .expect("pack should build");
    let lookup_offset =
        usize::try_from(artifact.header.lookup_offset).expect("lookup offset should fit in usize");
    let first_offset = lookup_offset;
    let second_offset = lookup_offset + LOOKUP_ENTRY_LEN;
    let first_entry = artifact.bytes[first_offset..first_offset + LOOKUP_ENTRY_LEN].to_vec();
    let second_entry = artifact.bytes[second_offset..second_offset + LOOKUP_ENTRY_LEN].to_vec();
    let first_icon_id = u32::from_le_bytes(
        first_entry[ICON_ID_RANGE.clone()]
            .try_into()
            .expect("icon id bytes should exist"),
    );
    let second_icon_id = u32::from_le_bytes(
        second_entry[ICON_ID_RANGE.clone()]
            .try_into()
            .expect("icon id bytes should exist"),
    );

    let (target_entry, impersonator_offset) = if first_icon_id == 1 && second_icon_id == 0 {
        (first_entry, second_offset)
    } else if first_icon_id == 0 && second_icon_id == 1 {
        (second_entry, first_offset)
    } else {
        panic!("expected alpha/beta icon ids 0 and 1");
    };

    artifact.bytes[impersonator_offset + HASH_RANGE.start..impersonator_offset + HASH_RANGE.end]
        .copy_from_slice(&target_entry[HASH_RANGE]);
    artifact.bytes[impersonator_offset + GUARD_RANGE.start..impersonator_offset + GUARD_RANGE.end]
        .copy_from_slice(&target_entry[GUARD_RANGE]);

    let mut runtime = IconPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes))
        .expect("runtime should build");

    let beta = runtime
        .resolve_glyph("beta", IconGlyphVariant::Outlined)
        .expect("beta should still resolve");

    assert_eq!(beta.name, "beta");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn mmap_runtime_resolves_real_asset_icon() {
    let artifact =
        build_icon_pack_from_manifest_bytes(ASSET_MANIFEST.as_bytes(), IconPackBuildCfg::default())
            .expect("asset manifest pack should build");
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should work")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("svg-icon-pack-{unique}.bin"));
    fs::write(&path, &artifact.bytes).expect("pack bytes should write");

    let mut runtime = IconPackRuntime::from_mmap_file_with_cfg(
        &path,
        IconPackRuntimeCfg::new().with_block_cache_capacity(4),
    )
    .expect("mmap runtime should build");
    let glyph = runtime
        .resolve_glyph("account-book", IconGlyphVariant::Outlined)
        .expect("account-book outlined should resolve");
    assert_eq!(glyph.name, "account-book");
    assert_eq!(glyph.variant, IconGlyphVariant::Outlined);
    assert_eq!(runtime.cached_block_count(), 1);

    let _ = fs::remove_file(&path);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn mmap_runtime_from_opened_handle_resolves_real_asset_icon() {
    let artifact =
        build_icon_pack_from_manifest_bytes(ASSET_MANIFEST.as_bytes(), IconPackBuildCfg::default())
            .expect("asset manifest pack should build");
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should work")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("svg-icon-pack-opened-{unique}.bin"));
    fs::write(&path, &artifact.bytes).expect("pack bytes should write");

    let mmap = rs_mmap::ReadOnlyMmap::open(&path).expect("mmap handle should open");
    let mut runtime = IconPackRuntime::from_mmap_with_cfg(
        mmap,
        IconPackRuntimeCfg::new().with_block_cache_capacity(4),
    )
    .expect("mmap runtime should build from existing handle");
    let glyph = runtime
        .resolve_glyph("account-book", IconGlyphVariant::Outlined)
        .expect("account-book outlined should resolve");
    assert_eq!(glyph.name, "account-book");
    assert_eq!(glyph.variant, IconGlyphVariant::Outlined);
    assert_eq!(runtime.cached_block_count(), 1);

    let _ = fs::remove_file(&path);
}

#[test]
fn path_commands_require_operands_and_close_has_no_implicit_repeat() {
    for input in ["M0 0 L", "M0 0 Z 1"] {
        let path = rs_svg::SvgPathData::new(input).unwrap();
        assert!(rs_svg::parse_path_commands(&path).is_err());
    }
}
