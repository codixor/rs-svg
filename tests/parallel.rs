#![cfg(feature = "parallel")]
use rs_svg::{SvgPackBuildCfg, SvgPackRuntime, build_svg_pack_from_manifest_bytes, svg_sha256_hex};
use std::sync::Arc;

#[test]
fn assets_keep_offsets_and_ids_across_windows_and_partial_blocks() {
    let assets: Vec<_> = (0..37)
        .rev()
        .map(|i| {
            let content = format!("<svg><title>{i}</title></svg>");
            serde_json::json!({"key":format!("item-{i}"),"content":content,
                           "bytes":content.len(),"sha256":svg_sha256_hex(&content)})
        })
        .collect();
    let json = serde_json::to_vec(&serde_json::json!({
        "schema":"rs-svg.svg_pack.v1","pack_id":"test",
        "stats":{"asset_count":assets.len()}, "assets":assets
    }))
    .expect("fixture");
    let build = |n| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build()
            .expect("pool")
            .install(|| {
                build_svg_pack_from_manifest_bytes(&json, SvgPackBuildCfg::new().with_block_size(2))
                    .expect("build")
                    .bytes
            })
    };
    let bytes = build(2);
    assert_eq!(bytes, build(1));
    let mut reader = SvgPackRuntime::from_bytes(Arc::from(bytes)).expect("pack");
    for i in 0..37 {
        let asset = reader.resolve_asset(&format!("item-{i}")).expect("asset");
        assert_eq!(asset.content, format!("<svg><title>{i}</title></svg>"));
    }
}

#[test]
#[cfg(feature = "icon-pack")]
fn icon_pack_bytes_are_stable_across_worker_counts() {
    use rs_svg::{IconPackBuildCfg, build_icon_pack_from_manifest_bytes};
    let build = |n| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build()
            .expect("pool")
            .install(|| {
                build_icon_pack_from_manifest_bytes(
                    include_bytes!("../assets/icon_manifest.json"),
                    IconPackBuildCfg::new(),
                )
                .expect("pack")
                .bytes
            })
    };
    assert_eq!(build(1), build(2));
}
