#![allow(non_snake_case)]

use std::{
    fs,
    hint::black_box,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use criterion::{Criterion, criterion_group, criterion_main};
use rs_svg::{
    IconGlyphVariant, IconManifest, IconPackArtifact, IconPackBuildCfg, IconPackRuntime,
    IconPackRuntimeCfg, build_icon_pack_from_manifest, build_icon_pack_from_manifest_bytes,
};

const ASSET_MANIFEST: &str = include_str!("../assets/icon_manifest.json");

fn build_pack() -> IconPackArtifact {
    build_icon_pack_from_manifest_bytes(ASSET_MANIFEST.as_bytes(), IconPackBuildCfg::default())
        .expect("asset manifest pack should build")
}

fn parse_manifest() -> IconManifest {
    serde_json::from_str(ASSET_MANIFEST).expect("asset manifest should parse")
}

fn bench_icon_pack_build(c: &mut Criterion) {
    c.bench_function("icon_pack/parse_manifest_serde_json", |b| {
        b.iter(|| black_box(parse_manifest()));
    });

    let manifest = parse_manifest();

    c.bench_function("icon_pack/build_from_parsed_manifest", |b| {
        b.iter(|| {
            black_box(
                build_icon_pack_from_manifest(black_box(&manifest), IconPackBuildCfg::default())
                    .expect("pack should build from parsed manifest"),
            );
        });
    });

    c.bench_function("icon_pack/build_asset_manifest", |b| {
        b.iter(|| black_box(build_pack()));
    });
}

fn bench_icon_pack_runtime(c: &mut Criterion) {
    let artifact = build_pack();
    let bytes = Arc::<[u8]>::from(artifact.bytes.clone());

    c.bench_function("icon_pack/runtime_from_bytes", |b| {
        b.iter(|| {
            black_box(IconPackRuntime::from_bytes(bytes.clone()).expect("runtime should build"));
        });
    });

    let mut runtime = IconPackRuntime::from_bytes(bytes).expect("runtime should build");
    let mut cached_runtime = IconPackRuntime::from_bytes_with_cfg(
        Arc::<[u8]>::from(artifact.bytes.clone()),
        IconPackRuntimeCfg::new().with_block_cache_capacity(32),
    )
    .expect("cached runtime should build");
    black_box(
        cached_runtime
            .resolve_glyph("account-book", IconGlyphVariant::Outlined)
            .expect("warm cache should resolve"),
    );
    black_box(
        cached_runtime
            .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
            .expect("warm cache should resolve"),
    );

    c.bench_function("icon_pack/resolve_hot_account_book_outlined", |b| {
        b.iter(|| {
            black_box(
                runtime
                    .resolve_glyph("account-book", IconGlyphVariant::Outlined)
                    .expect("icon should resolve"),
            );
        });
    });

    c.bench_function("icon_pack/resolve_hot_account_book_outlined_cached", |b| {
        b.iter(|| {
            black_box(
                cached_runtime
                    .resolve_glyph("account-book", IconGlyphVariant::Outlined)
                    .expect("icon should resolve"),
            );
        });
    });

    c.bench_function("icon_pack/resolve_hot_orbit_loader", |b| {
        b.iter(|| {
            black_box(
                runtime
                    .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
                    .expect("loader should resolve"),
            );
        });
    });

    c.bench_function("icon_pack/resolve_hot_orbit_loader_cached", |b| {
        b.iter(|| {
            black_box(
                cached_runtime
                    .resolve_glyph("orbit-animated", IconGlyphVariant::Loader)
                    .expect("loader should resolve"),
            );
        });
    });

    #[cfg(not(target_arch = "wasm32"))]
    {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should work")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("svg-icon-pack-bench-{unique}.bin"));
        fs::write(&path, &artifact.bytes).expect("pack bytes should write");

        c.bench_function("icon_pack/runtime_from_mmap_file", |b| {
            b.iter(|| {
                black_box(
                    IconPackRuntime::from_mmap_file(&path).expect("mmap runtime should build"),
                );
            });
        });

        let opened_mmap = rs_mmap::ReadOnlyMmap::open(&path).expect("mmap handle should open");
        c.bench_function("icon_pack/runtime_from_opened_mmap_handle", |b| {
            b.iter(|| {
                black_box(
                    IconPackRuntime::from_mmap(opened_mmap.clone())
                        .expect("mmap runtime should build from existing handle"),
                );
            });
        });

        let _ = fs::remove_file(path);
    }
}

criterion_group!(benches, bench_icon_pack_build, bench_icon_pack_runtime);
criterion_main!(benches);
