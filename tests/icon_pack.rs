use std::{
    fs,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use rs_svg::{
    IconGlyphMarkupCfg, IconGlyphVariant, IconLayerData, IconManifest, IconManifestNode,
    IconPackBuildCfg, IconPackError, IconPackRuntime, IconPackRuntimeCfg,
    build_icon_pack_from_manifest, build_icon_pack_from_manifest_bytes, render_packed_icon_markup,
    try_render_packed_icon_markup,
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
              "strokeOpacity": 0.24,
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
        "colorInterpolationFilters": "sRGB",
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
    assert!(close_markup.contains("stroke-opacity=\"0.24\""));
    assert!(close_markup.contains("stroke-linecap=\"round\""));
    assert!(close_markup.contains("stroke-linejoin=\"round\""));

    let loader = runtime
        .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
        .expect("loader icon should resolve");
    let loader_markup = render_packed_icon_markup(&loader, IconGlyphMarkupCfg::default());
    assert!(loader_markup.contains("aria-label=\"Orbit loader\""));
    assert!(loader_markup.contains("color-interpolation-filters=\"sRGB\""));
    assert!(loader_markup.contains("<circle"));
    assert!(loader_markup.contains("<animateTransform"));
    assert!(loader_markup.contains("<animate"));
}

#[test]
fn invalid_xml_names_reject_the_whole_icon() {
    let manifest: IconManifest = rs_json::from_str(SAMPLE_MANIFEST).unwrap();
    let invalid = rs_svg::IconAttrPair {
        name: "two names".into(),
        value: String::new(),
    };
    let mut root = rs_svg::PackedIconGlyph::try_from(&manifest.icons[0]).unwrap();
    let mut path = root.clone();
    let mut node = rs_svg::PackedIconGlyph::try_from(&manifest.icons[1]).unwrap();
    let mut tag = node.clone();
    root.svg_attrs.push(invalid.clone());
    let IconLayerData::Paths(paths) = &mut path.layers[0].data else {
        panic!("expected paths")
    };
    paths[0].attrs.push(invalid.clone());
    let IconLayerData::Nodes(nodes) = &mut node.layers[0].data else {
        panic!("expected nodes")
    };
    nodes[0].children.push(rs_svg::IconNodeArtifact {
        tag: "g".into(),
        attrs: [invalid].into_iter().collect(),
        children: vec![],
        text: None,
    });
    let IconLayerData::Nodes(nodes) = &mut tag.layers[0].data else {
        panic!("expected nodes")
    };
    nodes[0].tag = "bad tag".into();
    for glyph in [root, path, node, tag] {
        let cfg = IconGlyphMarkupCfg::default();
        assert!(matches!(
            try_render_packed_icon_markup(&glyph, cfg),
            Err(IconPackError::InvalidGlyph(_))
        ));
        assert_eq!(render_packed_icon_markup(&glyph, cfg), "");
    }
}

#[test]
fn packed_icon_xml_attributes_round_trip_whitespace_and_empty_values() {
    let mut manifest: IconManifest = rs_json::from_str(SAMPLE_MANIFEST).unwrap();
    let icon = &mut manifest.icons[1];
    let value = "  a\t\r\n\"<&  ";
    icon.svg_attrs.insert("ariaLabel".into(), value.into());
    icon.layers[0].name = " track ".into();
    icon.layers[0].nodes[0]
        .attrs
        .insert("data-empty".into(), "".into());
    let glyph = rs_svg::PackedIconGlyph::try_from(&*icon).unwrap();
    let markup = try_render_packed_icon_markup(&glyph, IconGlyphMarkupCfg::default()).unwrap();
    let xml = roxmltree::Document::parse(&markup).unwrap();
    assert_eq!(xml.root_element().attribute("aria-label"), Some(value));
    let group = xml.root_element().first_element_child().unwrap();
    assert_eq!(group.attribute("data-icon-layer"), Some(" track "));
    assert_eq!(
        group.first_element_child().unwrap().attribute("data-empty"),
        Some("")
    );
}

#[test]
fn typed_pack_roundtrips_64_node_levels_and_rejects_the_65th() {
    let mut manifest: IconManifest = rs_json::from_str(SAMPLE_MANIFEST).unwrap();
    let branch = |children| IconManifestNode {
        tag: "g".to_string(),
        attrs: serde_json::Map::new(),
        text: None,
        children,
    };
    let tree = (1..64).fold(branch(vec![]), |child, _| branch(vec![child]));
    manifest.icons[1].layers[0].nodes = vec![tree];

    let pack = build_icon_pack_from_manifest(&manifest, IconPackBuildCfg::default()).unwrap();
    let mut runtime = IconPackRuntime::from_bytes(pack.bytes.into()).unwrap();
    let glyph = runtime
        .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
        .unwrap();
    let IconLayerData::Nodes(nodes) = &glyph.layers[0].data else {
        panic!("expected nodes");
    };
    let depth = std::iter::successors(nodes.first(), |node| node.children.first()).count();
    assert_eq!(depth, 64);

    let children = std::mem::take(&mut manifest.icons[1].layers[0].nodes);
    manifest.icons[1].layers[0].nodes.push(branch(children));
    assert!(matches!(
        build_icon_pack_from_manifest(&manifest, IconPackBuildCfg::default()),
        Err(IconPackError::InvalidManifest(_))
    ));
}

#[cfg(feature = "icons-loader")]
#[test]
fn bundled_loader_markup_preserves_the_source_element_tree() {
    fn compare(source: roxmltree::Node<'_, '_>, rendered: roxmltree::Node<'_, '_>) {
        assert_eq!(source.tag_name(), rendered.tag_name());
        assert_eq!(source.attributes().len(), rendered.attributes().len());
        for attr in source.attributes() {
            let rendered_attr = rendered
                .attributes()
                .find(|other| other.namespace() == attr.namespace() && other.name() == attr.name());
            assert_eq!(
                rendered_attr.map(|a| a.value()),
                Some(attr.value()),
                "{} on {}",
                attr.name(),
                source.tag_name().name()
            );
        }
        let children = source.children().filter(roxmltree::Node::is_element);
        let rendered_children = rendered.children().filter(roxmltree::Node::is_element);
        assert_eq!(children.clone().count(), rendered_children.clone().count());
        for (source_child, rendered_child) in children.zip(rendered_children) {
            compare(source_child, rendered_child);
        }
    }

    for (name, source) in [
        (
            "progress-neo",
            include_str!("../assets/source-icons/loader/progress-neo.svg"),
        ),
        (
            "liquid-blob",
            include_str!("../assets/source-icons/loader/liquid-blob.svg"),
        ),
    ] {
        let glyph = rs_svg::resolve_builtin_icon_glyph(name, IconGlyphVariant::Loader).unwrap();
        let markup = render_packed_icon_markup(
            &glyph,
            IconGlyphMarkupCfg::new()
                .with_xmlns(true)
                .with_default_focusable(false),
        );
        compare(
            roxmltree::Document::parse(source).unwrap().root_element(),
            roxmltree::Document::parse(&markup).unwrap().root_element(),
        );
    }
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

#[cfg(feature = "icons-outlined")]
#[test]
fn builtin_icon_runtime_resolves_known_ant_icons() {
    use rs_svg::resolve_builtin_icon_glyph;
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
fn rs_json_preserves_public_maps_and_attribute_values() {
    let mut manifest: IconManifest = rs_json::from_str(SAMPLE_MANIFEST).unwrap();
    let attrs: &mut serde_json::Map<String, serde_json::Value> = &mut manifest.icons[0].svg_attrs;
    attrs.insert(
        "data-text".into(),
        serde_json::Value::String("  أهلاً  ".into()),
    );
    attrs.insert(
        "data-options".into(),
        rs_json::from_str("[true,null,1.25]").unwrap(),
    );
    let pack = build_icon_pack_from_manifest(&manifest, IconPackBuildCfg::new()).unwrap();
    let mut reader = IconPackRuntime::from_bytes(Arc::from(pack.bytes)).unwrap();
    let glyph = reader
        .resolve_glyph("close", IconGlyphVariant::Outlined)
        .unwrap();
    let value = |name: &str| {
        glyph
            .svg_attrs
            .iter()
            .find(|a| a.name == name)
            .unwrap()
            .value
            .as_str()
    };
    assert_eq!(value("data-text"), "  أهلاً  ");
    assert_eq!(value("data-options"), "[true,null,1.25]");
}

#[test]
fn rejects_trailing_icon_document_without_echoing_input() {
    let input = format!(r#"{SAMPLE_MANIFEST} {{"private":"hidden-value"}}"#);
    let result = build_icon_pack_from_manifest_bytes(input.as_bytes(), IconPackBuildCfg::new());
    let Err(IconPackError::ManifestJson(message)) = result else {
        panic!("trailing document must be rejected");
    };
    assert!(!message.contains("hidden-value"));
}

#[test]
fn mixed_layers_and_duplicate_normalized_keys_are_rejected() {
    let mut manifest: IconManifest = rs_json::from_str(SAMPLE_MANIFEST).unwrap();
    let nodes = manifest.icons[1].layers[0].nodes.clone();
    manifest.icons[0].layers[0].nodes = nodes;
    assert!(matches!(
        build_icon_pack_from_manifest(&manifest, IconPackBuildCfg::new()),
        Err(IconPackError::InvalidManifest(_))
    ));
    let dup = COLLISION_MANIFEST.replace("\"beta\"", "\"alpha\"");
    // Normalize the second variant before comparing the lookup keys.
    let last = dup.rfind("\"outlined\"").unwrap();
    let mut normalized = dup.clone();
    normalized.replace_range(last..last + 10, "\" outlined \"");
    for bytes in [dup.as_bytes(), normalized.as_bytes()] {
        assert!(matches!(
            build_icon_pack_from_manifest_bytes(bytes, IconPackBuildCfg::new().with_block_size(1)),
            Err(IconPackError::InvalidManifest(_))
        ));
    }
    let mut distinct: IconManifest = rs_json::from_str(&dup).unwrap();
    distinct.icons[1].variant = "filled".into();
    assert!(build_icon_pack_from_manifest(&distinct, IconPackBuildCfg::new()).is_ok());
}

#[test]
fn normalized_and_generated_attributes_must_be_unique_on_each_element() {
    let m: IconManifest = rs_json::from_str(SAMPLE_MANIFEST).unwrap();
    let attr = |name: &str| rs_svg::IconAttrPair {
        name: name.into(),
        value: "x".into(),
    };
    let assert_duplicate = |glyph: &rs_svg::PackedIconGlyph| {
        assert!(matches!(
            try_render_packed_icon_markup(glyph, IconGlyphMarkupCfg::new().with_xmlns(true)),
            Err(IconPackError::InvalidGlyph(_))
        ));
    };
    let mut root = rs_svg::PackedIconGlyph::try_from(&m.icons[0]).unwrap();
    for key in ["viewBox", "xmlns", "xmlns:xlink"] {
        root.svg_attrs.push(attr(key));
        assert_duplicate(&root);
        root.svg_attrs.pop();
    }
    root.svg_attrs
        .extend([attr("ariaLabel"), attr("aria-label")]);
    assert_duplicate(&root);
    root.svg_attrs.clear();
    let IconLayerData::Paths(paths) = &mut root.layers[0].data else {
        panic!()
    };
    paths[0].attrs.push(attr("stroke-width"));
    assert_duplicate(&root);
    let mut nested = rs_svg::PackedIconGlyph::try_from(&m.icons[1]).unwrap();
    let IconLayerData::Nodes(nodes) = &mut nested.layers[0].data else {
        panic!()
    };
    let mut child = nodes[0].clone();
    child.attrs.extend([attr("class"), attr("className")]);
    nodes[0].children.push(child);
    assert_duplicate(&nested);
}
