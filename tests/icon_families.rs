use std::path::Path;

#[test]
fn pack_file_is_generated_only_for_bundled_families() {
    let bundled = cfg!(any(
        feature = "icons-outlined",
        feature = "icons-filled",
        feature = "icons-twotone",
        feature = "icons-loader"
    ));
    assert_eq!(
        Path::new(env!("OUT_DIR"))
            .join("builtin_icon_pack.bin")
            .is_file(),
        bundled
    );
}

#[cfg(any(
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
    for (variant, enabled) in [
        (IconGlyphVariant::Outlined, cfg!(feature = "icons-outlined")),
        (IconGlyphVariant::Filled, cfg!(feature = "icons-filled")),
        (IconGlyphVariant::TwoTone, cfg!(feature = "icons-twotone")),
        (IconGlyphVariant::Loader, cfg!(feature = "icons-loader")),
    ] {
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
