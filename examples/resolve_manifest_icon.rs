use std::sync::Arc;

use rs_svg::{
    IconGlyphMarkupCfg, IconGlyphVariant, IconPackBuildCfg, IconPackRuntime,
    build_icon_pack_from_manifest_bytes, render_packed_icon_markup,
};

const SAMPLE_MANIFEST: &str = r#"
{
  "version": 1,
  "stats": {
    "iconCount": 1,
    "variantCounts": {
      "outlined": 1
    }
  },
  "icons": [
    {
      "name": "check-demo",
      "variant": "outlined",
      "viewBox": [0, 0, 24, 24],
      "layers": [
        {
          "name": "main",
          "paths": [
            {
              "d": "M5 12L10 17L19 7",
              "stroke": "currentColor",
              "strokeWidth": 2,
              "strokeLinecap": "round",
              "strokeLinejoin": "round",
              "fill": "none"
            }
          ]
        }
      ]
    }
  ]
}
"#;

fn main() -> Result<(), rs_svg::IconPackError> {
    let artifact = build_icon_pack_from_manifest_bytes(
        SAMPLE_MANIFEST.as_bytes(),
        IconPackBuildCfg::default(),
    )?;
    let mut runtime = IconPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes))?;
    let glyph = runtime.resolve_glyph("check-demo", IconGlyphVariant::Outlined)?;
    let markup = render_packed_icon_markup(&glyph, IconGlyphMarkupCfg::default());

    println!("Resolved icon: {}", glyph.name);
    println!("Variant: {}", glyph.variant.as_str());
    println!(
        "Cached blocks after decode: {}",
        runtime.cached_block_count()
    );
    println!("{markup}");

    Ok(())
}
