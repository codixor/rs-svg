use rs_svg::{
    IconPackBuildCfg, SvgArtifact, SvgMarkup, SvgRenderCfg, SvgSourceName,
    build_icon_pack_from_manifest_bytes, render_svg_artifact, render_svg_artifacts,
};

// Report medians for warmed, equally sized batches. No machine-specific speed assertion.
fn measure<T>(label: &str, mut run: impl FnMut() -> T) {
    use std::{hint::black_box, time::Instant};
    black_box(run());
    let mut samples = [0; 11];
    for sample in &mut samples {
        let start = Instant::now();
        black_box(run());
        *sample = start.elapsed().as_micros();
    }
    samples.sort_unstable();
    println!("{label}: {} us/batch (median of 11)", samples[5]);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = SvgArtifact::new(
        SvgSourceName::new("circle.svg")?,
        SvgMarkup::new(
            r#"<svg width="96" height="96" xmlns="http://www.w3.org/2000/svg"><circle cx="48" cy="48" r="43" fill="blue"/></svg>"#,
        )?,
        None,
        None,
    );
    let icons = vec![source; 128];
    let cfg = SvgRenderCfg::new();
    let serial = || {
        icons
            .iter()
            .map(|icon| render_svg_artifact(icon, cfg))
            .collect::<Vec<_>>()
    };
    let parallel = || render_svg_artifacts(&icons, cfg);
    let images = serial();
    assert!(images.iter().all(Result::is_ok));
    assert_eq!(images, parallel());
    let pack = || {
        build_icon_pack_from_manifest_bytes(
            include_bytes!("../assets/icon_manifest.json"),
            IconPackBuildCfg::new(),
        )
        .expect("valid bundled manifest")
        .bytes
    };
    let one = rayon::ThreadPoolBuilder::new().num_threads(1).build()?;
    assert_eq!(pack(), one.install(pack));
    measure("manifest pack one worker", || one.install(pack));
    measure("manifest pack current pool", pack);
    measure("128 raster images serial", serial);
    measure("128 raster images parallel", parallel);
    Ok(())
}
