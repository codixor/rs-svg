#![no_main]
use libfuzzer_sys::fuzz_target;
use rs_svg::{IconPackRuntime, SvgPackRuntime, SvgPathData, parse_path_commands};
use rs_svg::{SvgArtifact, SvgMarkup, SvgParseCfg, SvgSourceName, parse_svg};
use std::sync::Arc;

fuzz_target!(|bytes: &[u8]| {
    let bytes: Arc<[u8]> = bytes.into();
    let _ = IconPackRuntime::from_bytes(Arc::clone(&bytes));
    let _ = SvgPackRuntime::from_bytes(Arc::clone(&bytes));
    if let Ok(text) = std::str::from_utf8(&bytes) {
        if let Ok(path) = SvgPathData::new(text) {
            let _ = parse_path_commands(&path);
        }
        if let Ok(markup) = SvgMarkup::new(text) {
            let source = SvgArtifact::new(SvgSourceName::new("fuzz").unwrap(), markup, None, None);
            let _ = parse_svg(source, SvgParseCfg::default());
        }
    }
});
