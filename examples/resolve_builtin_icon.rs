use rs_svg::{
    IconGlyphMarkupCfg, IconGlyphVariant, render_packed_icon_markup, resolve_builtin_icon_glyph,
};

fn main() -> Result<(), rs_svg::IconPackError> {
    let glyph = resolve_builtin_icon_glyph("close", IconGlyphVariant::Outlined)?;
    let markup = render_packed_icon_markup(&glyph, IconGlyphMarkupCfg::default());

    println!("Resolved icon: {}", glyph.name);
    println!("Variant: {}", glyph.variant.as_str());
    println!("View box: {:?}", glyph.view_box);
    println!("{markup}");

    Ok(())
}
