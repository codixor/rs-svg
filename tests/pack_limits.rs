use rs_svg::{
    SvgPackBuildCfg, SvgPackManifest, SvgPackManifestAsset, SvgPackManifestStats, SvgPackRuntime,
    build_svg_pack_from_manifest, build_svg_pack_from_manifest_bytes, svg_sha256_hex,
};

fn manifest(content: String) -> SvgPackManifest {
    SvgPackManifest {
        schema: "rs-svg.svg_pack.v1".into(),
        pack_id: "preview".into(),
        stats: SvgPackManifestStats {
            asset_count: 1,
            page_count: 0,
            ayah_count: 0,
        },
        assets: vec![SvgPackManifestAsset {
            key: "page".into(),
            kind: None,
            sha256: svg_sha256_hex(&content),
            bytes: content.len(),
            content,
            view_box: None,
            page: None,
            surahs: vec![],
            ayahs: vec![],
        }],
    }
}

#[test]
fn large_svg_tokens_match_typed_and_json_builders_and_both_readers() {
    // Escapes count toward the JSON token budget even for shorter SVG input.
    for body in [
        "a".repeat((1 << 20) - 24),
        "a".repeat((1 << 20) - 23),
        "\"".repeat(530_000),
    ] {
        let input = manifest(format!("<svg><desc>{body}</desc></svg>"));
        let cfg = SvgPackBuildCfg::new();
        let pack = build_svg_pack_from_manifest(&input, cfg).unwrap();
        let json = rs_json::to_vec(&input).unwrap();
        assert_eq!(
            build_svg_pack_from_manifest_bytes(&json, cfg)
                .unwrap()
                .bytes,
            pack.bytes
        );
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir =
                std::env::temp_dir().join(format!("rs-svg-large-token-{}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            let file = dir.join("pack.bin");
            std::fs::write(&file, &pack.bytes).unwrap();
            let mut runtime = SvgPackRuntime::from_mmap_file(&file).unwrap();
            assert_eq!(
                runtime.resolve_asset("page").unwrap().content,
                input.assets[0].content
            );
            drop(runtime);
            std::fs::remove_file(file).unwrap();
            std::fs::remove_dir(dir).unwrap();
        }
        let mut runtime = SvgPackRuntime::from_bytes(pack.bytes.into()).unwrap();
        assert_eq!(
            runtime.resolve_asset("page").unwrap().content,
            input.assets[0].content
        );
    }
}

#[test]
fn readers_accept_a_large_asset_from_the_0_2_5_writer() {
    // Built with v0.2.5, the manifest helper above and default build options.
    // Keep this input fixed so a writer change cannot mask a reader regression.
    let bytes = include_bytes!("fixtures/large-token-v0.2.5.bin");
    let body = "a".repeat((1 << 20) - 23);
    let expected = format!("<svg><desc>{body}</desc></svg>");
    let mut reader = SvgPackRuntime::from_bytes(bytes.to_vec().into()).unwrap();
    assert_eq!(reader.resolve_asset("page").unwrap().content, expected);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/large-token-v0.2.5.bin");
        let mut mapped = SvgPackRuntime::from_mmap_file(path).unwrap();
        assert_eq!(mapped.resolve_asset("page").unwrap().content, expected);
    }
}
