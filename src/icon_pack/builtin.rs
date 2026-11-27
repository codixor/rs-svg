use std::sync::{Arc, LazyLock, Mutex};

use super::{
    IconGlyphVariant, IconPackError, IconPackRuntime, IconPackRuntimeCfg, PackedIconGlyph,
};

const BUILTIN_ICON_PACK_BYTES: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/builtin_icon_pack.bin"));

static BUILTIN_ICON_RUNTIME: LazyLock<Result<Mutex<IconPackRuntime>, String>> =
    LazyLock::new(|| {
        let runtime = IconPackRuntime::from_bytes_with_cfg(
            Arc::<[u8]>::from(BUILTIN_ICON_PACK_BYTES),
            IconPackRuntimeCfg::new().with_block_cache_capacity(16),
        )
        .map_err(|error| error.to_string())?;
        Ok(Mutex::new(runtime))
    });

/// Looks up a glyph in the icon families enabled at compile time.
///
/// Enable `icons` for the complete catalog or select individual `icons-*` features.
///
/// # Errors
///
/// Returns [`IconPackError::MissingIcon`] when the bundled catalog does not contain
/// the requested name and variant. Pack initialization or decoding errors are propagated.
pub fn resolve_builtin_icon_glyph(
    name: &str,
    variant: IconGlyphVariant,
) -> Result<PackedIconGlyph, IconPackError> {
    let runtime = match BUILTIN_ICON_RUNTIME.as_ref() {
        Ok(runtime) => runtime,
        Err(error) => return Err(IconPackError::BuiltinInit(error.clone())),
    };
    let mut runtime = match runtime.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    runtime.resolve_glyph(name, variant)
}
