#[cfg(any(
    feature = "icons",
    feature = "icons-outlined",
    feature = "icons-filled",
    feature = "icons-twotone",
    feature = "icons-loader"
))]
#[test]
fn pack_contains_exactly_the_enabled_families() {
    use rs_svg::{
        IconGlyphVariant, IconManifest, IconPackError, IconPackRuntime, resolve_builtin_icon_glyph,
    };

    let manifest: IconManifest =
        serde_json::from_str(include_str!("../assets/icon_manifest.json")).unwrap();
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/builtin_icon_pack.bin"));
    let pack = IconPackRuntime::from_bytes(bytes.as_slice().into()).unwrap();
    let mut expected = 0;
    // CI passes its requested features so unexpected transitive families are caught too.
    let requested = std::env::var("RS_SVG_TEST_ICON_FEATURES").ok();
    for (variant, feature, enabled) in [
        (
            IconGlyphVariant::Outlined,
            "icons-outlined",
            cfg!(feature = "icons-outlined"),
        ),
        (
            IconGlyphVariant::Filled,
            "icons-filled",
            cfg!(feature = "icons-filled"),
        ),
        (
            IconGlyphVariant::TwoTone,
            "icons-twotone",
            cfg!(feature = "icons-twotone"),
        ),
        (
            IconGlyphVariant::Loader,
            "icons-loader",
            cfg!(feature = "icons-loader"),
        ),
    ] {
        let enabled = requested
            .as_ref()
            .map_or(cfg!(feature = "icons") || enabled, |list| {
                list.split(',').any(|f| f == "icons" || f == feature)
            });
        let icons = manifest
            .icons
            .iter()
            .filter(|icon| icon.variant == variant.as_str());
        let name = &icons
            .clone()
            .next()
            .expect("manifest has icons for each family")
            .name;
        let result = resolve_builtin_icon_glyph(name, variant);
        if enabled {
            assert_eq!(result.unwrap().name, *name);
            expected += icons.count();
        } else {
            assert!(matches!(result, Err(IconPackError::MissingIcon { .. })));
        }
    }
    assert_eq!(pack.header().icon_count as usize, expected);
}
