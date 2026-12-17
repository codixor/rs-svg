use std::{env, fs, path::PathBuf};

#[path = "../src/pack_format.rs"]
mod pack_format;
use pack_format::{check_icon_node_depth, next_block_offset};

use lz4_flex::block::compress;
use rapidhash::v3::{DEFAULT_RAPID_SECRETS, RapidSecrets, rapidhash_v3_seeded};
use serde::Deserialize;

const ICON_PACK_MAGIC: [u8; 4] = *b"UIPK";
const ICON_PACK_VERSION: u16 = 1;
const ICON_PACK_CODEC_LZ4: u8 = 1;
const ICON_PACK_PRIMARY_SECRETS: RapidSecrets = DEFAULT_RAPID_SECRETS;
const ICON_PACK_GUARD_SECRETS: RapidSecrets = RapidSecrets::seed(0x9e37_79b9_7f4a_7c15);
const DEFAULT_BLOCK_SIZE: usize = 8;

#[derive(Clone, Debug, Deserialize)]
struct IconManifest {
    version: u32,
    icons: Vec<IconManifestIcon>,
}

#[derive(Clone, Debug, Deserialize)]
struct IconManifestIcon {
    name: String,
    variant: String,
    #[serde(rename = "viewBox")]
    view_box: [f32; 4],
    layers: Vec<IconManifestLayer>,
    #[serde(default)]
    width: Option<f32>,
    #[serde(default)]
    height: Option<f32>,
    #[serde(default, rename = "svgAttrs")]
    svg_attrs: rs_json::JsonMap,
}

#[derive(Clone, Debug, Deserialize)]
struct IconManifestLayer {
    name: String,
    #[serde(default)]
    paths: Vec<IconManifestPath>,
    #[serde(default)]
    nodes: Vec<IconManifestNode>,
}

#[derive(Clone, Debug, Deserialize)]
struct IconManifestPath {
    d: String,
    #[serde(flatten)]
    attrs: rs_json::JsonMap,
}

#[derive(Clone, Debug, Deserialize)]
struct IconManifestNode {
    tag: String,
    #[serde(default)]
    attrs: rs_json::JsonMap,
    #[serde(default)]
    children: Vec<IconManifestNode>,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum IconGlyphVariant {
    Outlined,
    Filled,
    TwoTone,
    Loader,
}

impl IconGlyphVariant {
    fn from_manifest(value: &str) -> Result<Self, String> {
        match value.trim() {
            "outlined" => Ok(Self::Outlined),
            "filled" => Ok(Self::Filled),
            "twotone" => Ok(Self::TwoTone),
            "loader" => Ok(Self::Loader),
            _ => Err(format!("unsupported icon variant `{value}`")),
        }
    }

    const fn as_u8(self) -> u8 {
        match self {
            Self::Outlined => 0,
            Self::Filled => 1,
            Self::TwoTone => 2,
            Self::Loader => 3,
        }
    }
}

#[derive(Clone, Debug)]
struct IconAttrPair {
    name: String,
    value: String,
}

#[derive(Clone, Debug)]
struct IconPathArtifact {
    d: String,
    attrs: Vec<IconAttrPair>,
}

#[derive(Clone, Debug)]
struct IconNodeArtifact {
    tag: String,
    attrs: Vec<IconAttrPair>,
    children: Vec<IconNodeArtifact>,
    text: Option<String>,
}

#[derive(Clone, Debug)]
enum IconLayerData {
    Paths(Vec<IconPathArtifact>),
    Nodes(Vec<IconNodeArtifact>),
}

#[derive(Clone, Debug)]
struct PackedIconLayer {
    name: String,
    data: IconLayerData,
}

#[derive(Clone, Debug)]
struct PackedIconGlyph {
    name: String,
    variant: IconGlyphVariant,
    view_box: [f32; 4],
    width: Option<f32>,
    height: Option<f32>,
    svg_attrs: Vec<IconAttrPair>,
    layers: Vec<PackedIconLayer>,
}

#[derive(Clone, Copy, Debug)]
struct IconPackLookupEntry {
    name_hash: u64,
    name_guard: u32,
    icon_id: u32,
    block_id: u32,
    slot_in_block: u8,
    variant: u8,
    flags: u16,
}

#[derive(Clone, Copy, Debug)]
struct IconPackBlockEntry {
    first_icon_id: u32,
    icon_count: u8,
    codec: u8,
    flags: u16,
    compressed_offset: u32,
    compressed_len: u32,
    raw_len: u32,
}

pub(super) fn generate() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_path = PathBuf::from("assets/icon_manifest.json");
    println!("cargo:rerun-if-changed={}", manifest_path.display());

    let manifest_bytes = fs::read(&manifest_path)?;
    let packed_bytes = build_icon_pack_from_manifest_bytes(&manifest_bytes)?;

    let out_path = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?)
        .join("builtin_icon_pack.bin");
    fs::write(out_path, packed_bytes)?;
    Ok(())
}

#[allow(clippy::too_many_lines)]
fn build_icon_pack_from_manifest_bytes(manifest_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let manifest: IconManifest =
        rs_json::from_slice_with_limits(manifest_bytes, pack_format::manifest_limits())
            .map_err(|error| error.to_string())?;
    if manifest.version != 1 {
        return Err(format!(
            "unsupported icon manifest version {}",
            manifest.version
        ));
    }

    let mut glyphs = Vec::new();
    for icon in &manifest.icons {
        let enabled = match IconGlyphVariant::from_manifest(&icon.variant)? {
            IconGlyphVariant::Outlined => cfg!(feature = "icons-outlined"),
            IconGlyphVariant::Filled => cfg!(feature = "icons-filled"),
            IconGlyphVariant::TwoTone => cfg!(feature = "icons-twotone"),
            IconGlyphVariant::Loader => cfg!(feature = "icons-loader"),
        };
        if enabled {
            glyphs.push(PackedIconGlyph::try_from(icon)?);
        }
    }
    glyphs.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.variant.as_u8().cmp(&right.variant.as_u8()))
    });

    if glyphs
        .windows(2)
        .any(|pair| pair[0].name == pair[1].name && pair[0].variant == pair[1].variant)
    {
        return Err("duplicate icon name and variant".into());
    }

    let mut lookup = Vec::with_capacity(glyphs.len());
    let mut blocks = Vec::new();
    let mut compressed_blocks = Vec::new();
    pack_format::for_each_block(
        &glyphs,
        DEFAULT_BLOCK_SIZE,
        |block_id, chunk| {
            let mut entries = Vec::with_capacity(chunk.len());
            let mut raw = Vec::new();
            encode_u16(checked_u16(chunk.len(), "icon block length")?, &mut raw);
            encode_u16(0, &mut raw);

            let meta_start = raw.len();
            raw.resize(meta_start + chunk.len() * 12, 0);

            let mut metas = Vec::with_capacity(chunk.len());
            let payload_base = raw.len();
            for (slot, glyph) in chunk.iter().enumerate() {
                let icon_id = checked_u32(block_id * DEFAULT_BLOCK_SIZE + slot, "icon id")?;
                let encoded = encode_packed_icon(glyph)?;
                let payload_offset = checked_u32(raw.len() - payload_base, "icon payload offset")?;
                let payload_len = checked_u32(encoded.len(), "icon payload length")?;
                raw.extend_from_slice(&encoded);
                metas.push((icon_id, payload_offset, payload_len));
                entries.push(IconPackLookupEntry {
                    name_hash: hash_icon_name(&glyph.name),
                    name_guard: hash_icon_name_guard(&glyph.name),
                    icon_id,
                    block_id: checked_u32(block_id, "icon block id")?,
                    slot_in_block: checked_u8(metas.len() - 1, "icon slot index")?,
                    variant: glyph.variant.as_u8(),
                    flags: 0,
                });
            }

            for (index, meta) in metas.iter().enumerate() {
                let offset = meta_start + index * 12;
                write_u32_into(meta.0, &mut raw[offset..offset + 4]);
                write_u32_into(meta.1, &mut raw[offset + 4..offset + 8]);
                write_u32_into(meta.2, &mut raw[offset + 8..offset + 12]);
            }

            if raw.len() > pack_format::MAX_PACK_BLOCK_BYTES {
                return Err("icon block exceeds 16 MiB".into());
            }
            let compressed = compress(&raw);
            let first_icon_id = metas.first().map_or(0, |meta| meta.0);
            let block = IconPackBlockEntry {
                first_icon_id,
                icon_count: checked_u8(chunk.len(), "icon count per block")?,
                codec: ICON_PACK_CODEC_LZ4,
                flags: 0,
                compressed_offset: 0,
                compressed_len: checked_u32(compressed.len(), "compressed block length")?,
                raw_len: checked_u32(raw.len(), "raw block length")?,
            };
            Ok::<_, String>((entries, block, compressed))
        },
        |(entries, block, compressed)| {
            lookup.extend(entries);
            blocks.push(block);
            compressed_blocks.push(compressed);
        },
    )?;

    lookup.sort_by(|left, right| {
        left.name_hash
            .cmp(&right.name_hash)
            .then_with(|| left.variant.cmp(&right.variant))
            .then_with(|| left.icon_id.cmp(&right.icon_id))
    });

    let header_len = 40usize;
    let lookup_bytes_len = lookup.len() * 24;
    let block_bytes_len = blocks.len() * 20;
    let lookup_offset = header_len as u64;
    let block_index_offset = lookup_offset + lookup_bytes_len as u64;
    let payload_offset = block_index_offset + block_bytes_len as u64;

    let mut running_payload_offset = 0u64;
    for block in &mut blocks {
        block.compressed_offset =
            next_block_offset(&mut running_payload_offset, block.compressed_len)?;
    }

    let capacity = usize::try_from(payload_offset + running_payload_offset)
        .map_err(|_| "icon pack size exceeds usize")?;
    let mut bytes = Vec::with_capacity(capacity);
    encode_header(
        checked_u32(glyphs.len(), "icon count")?,
        checked_u32(blocks.len(), "icon block count")?,
        lookup_offset,
        block_index_offset,
        payload_offset,
        &mut bytes,
    );
    for entry in &lookup {
        encode_lookup_entry(*entry, &mut bytes);
    }
    for entry in &blocks {
        encode_block_entry(*entry, &mut bytes);
    }
    for payload in &compressed_blocks {
        bytes.extend_from_slice(payload);
    }

    Ok(bytes)
}

impl TryFrom<&IconManifestIcon> for PackedIconGlyph {
    type Error = String;

    fn try_from(value: &IconManifestIcon) -> Result<Self, Self::Error> {
        let variant = IconGlyphVariant::from_manifest(&value.variant)?;
        let svg_attrs = map_to_attr_pairs(&value.svg_attrs)?;
        let mut layers = Vec::with_capacity(value.layers.len());
        for layer in &value.layers {
            if !layer.paths.is_empty() && !layer.nodes.is_empty() {
                return Err("a layer cannot contain both paths and nodes".into());
            }
            let data = if layer.paths.is_empty() {
                let mut nodes = Vec::with_capacity(layer.nodes.len());
                for node in &layer.nodes {
                    nodes.push(convert_node(node, 0)?);
                }
                IconLayerData::Nodes(nodes)
            } else {
                let mut paths = Vec::with_capacity(layer.paths.len());
                for path in &layer.paths {
                    paths.push(IconPathArtifact {
                        d: path.d.clone(),
                        attrs: map_to_attr_pairs(&path.attrs)?,
                    });
                }
                IconLayerData::Paths(paths)
            };
            layers.push(PackedIconLayer {
                name: layer.name.clone(),
                data,
            });
        }

        Ok(Self {
            name: value.name.clone(),
            variant,
            view_box: value.view_box,
            width: value.width,
            height: value.height,
            svg_attrs,
            layers,
        })
    }
}

fn convert_node(node: &IconManifestNode, depth: usize) -> Result<IconNodeArtifact, String> {
    check_icon_node_depth(depth)?;
    let mut children = Vec::with_capacity(node.children.len());
    for child in &node.children {
        children.push(convert_node(child, depth + 1)?);
    }
    Ok(IconNodeArtifact {
        tag: node.tag.clone(),
        attrs: map_to_attr_pairs(&node.attrs)?,
        children,
        text: node.text.clone(),
    })
}

fn map_to_attr_pairs(map: &rs_json::JsonMap) -> Result<Vec<IconAttrPair>, String> {
    let mut attrs = Vec::with_capacity(map.len());
    for (name, value) in map {
        // Strings are literal SVG attribute values, without JSON quoting.
        let value = match value {
            rs_json::JsonValue::String(text) => text.clone(),
            other => rs_json::to_string(other).map_err(|error| error.to_string())?,
        };
        attrs.push(IconAttrPair {
            name: name.clone(),
            value,
        });
    }
    attrs.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(attrs)
}

fn hash_icon_name(name: &str) -> u64 {
    rapidhash_v3_seeded(name.as_bytes(), &ICON_PACK_PRIMARY_SECRETS)
}

fn hash_icon_name_guard(name: &str) -> u32 {
    let hash = rapidhash_v3_seeded(name.as_bytes(), &ICON_PACK_GUARD_SECRETS);
    let bytes = hash.to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn encode_header(
    icon_count: u32,
    block_count: u32,
    lookup_offset: u64,
    block_index_offset: u64,
    payload_offset: u64,
    out: &mut Vec<u8>,
) {
    out.extend_from_slice(&ICON_PACK_MAGIC);
    encode_u16(ICON_PACK_VERSION, out);
    encode_u16(0, out);
    encode_u32(icon_count, out);
    encode_u32(block_count, out);
    encode_u64(lookup_offset, out);
    encode_u64(block_index_offset, out);
    encode_u64(payload_offset, out);
}

fn encode_lookup_entry(entry: IconPackLookupEntry, out: &mut Vec<u8>) {
    encode_u64(entry.name_hash, out);
    encode_u32(entry.icon_id, out);
    encode_u32(entry.block_id, out);
    out.push(entry.slot_in_block);
    out.push(entry.variant);
    encode_u16(entry.flags, out);
    encode_u32(entry.name_guard, out);
}

fn encode_block_entry(entry: IconPackBlockEntry, out: &mut Vec<u8>) {
    encode_u32(entry.first_icon_id, out);
    out.push(entry.icon_count);
    out.push(entry.codec);
    encode_u16(entry.flags, out);
    encode_u32(entry.compressed_offset, out);
    encode_u32(entry.compressed_len, out);
    encode_u32(entry.raw_len, out);
}

fn encode_packed_icon(icon: &PackedIconGlyph) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    encode_string(&icon.name, &mut out)?;
    out.push(icon.variant.as_u8());
    let mut flags = 0u8;
    if icon.width.is_some() {
        flags |= 1;
    }
    if icon.height.is_some() {
        flags |= 2;
    }
    out.push(flags);
    for value in icon.view_box {
        encode_f32(value, &mut out);
    }
    if let Some(width) = icon.width {
        encode_f32(width, &mut out);
    }
    if let Some(height) = icon.height {
        encode_f32(height, &mut out);
    }
    encode_attr_pairs(&icon.svg_attrs, &mut out)?;
    encode_u16(
        checked_u16(icon.layers.len(), "icon layer count")?,
        &mut out,
    );
    for layer in &icon.layers {
        encode_string(&layer.name, &mut out)?;
        match &layer.data {
            IconLayerData::Paths(paths) => {
                out.push(0);
                encode_u16(checked_u16(paths.len(), "icon path count")?, &mut out);
                for path in paths {
                    encode_string(&path.d, &mut out)?;
                    encode_attr_pairs(&path.attrs, &mut out)?;
                }
            }
            IconLayerData::Nodes(nodes) => {
                out.push(1);
                encode_u16(checked_u16(nodes.len(), "icon node count")?, &mut out);
                for node in nodes {
                    encode_node(node, &mut out, 0)?;
                }
            }
        }
    }
    Ok(out)
}

fn encode_node(node: &IconNodeArtifact, out: &mut Vec<u8>, depth: usize) -> Result<(), String> {
    check_icon_node_depth(depth)?;
    encode_string(&node.tag, out)?;
    let mut flags = 0u8;
    if node.text.is_some() {
        flags |= 1;
    }
    out.push(flags);
    encode_attr_pairs(&node.attrs, out)?;
    if let Some(text) = &node.text {
        encode_string(text, out)?;
    }
    encode_u16(checked_u16(node.children.len(), "child node count")?, out);
    for child in &node.children {
        encode_node(child, out, depth + 1)?;
    }
    Ok(())
}

fn encode_attr_pairs(attrs: &[IconAttrPair], out: &mut Vec<u8>) -> Result<(), String> {
    encode_u16(checked_u16(attrs.len(), "attribute count")?, out);
    for attr in attrs {
        encode_string(&attr.name, out)?;
        encode_string(&attr.value, out)?;
    }
    Ok(())
}

fn encode_string(value: &str, out: &mut Vec<u8>) -> Result<(), String> {
    let bytes = value.as_bytes();
    let len = u16::try_from(bytes.len()).map_err(|_| format!("string too long: {value}"))?;
    encode_u16(len, out);
    out.extend_from_slice(bytes);
    Ok(())
}

fn encode_u16(value: u16, out: &mut Vec<u8>) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn checked_u8(value: usize, what: &str) -> Result<u8, String> {
    u8::try_from(value).map_err(|_| format!("{what} {value} exceeds u8"))
}

fn checked_u16(value: usize, what: &str) -> Result<u16, String> {
    u16::try_from(value).map_err(|_| format!("{what} {value} exceeds u16"))
}

fn checked_u32(value: usize, what: &str) -> Result<u32, String> {
    u32::try_from(value).map_err(|_| format!("{what} {value} exceeds u32"))
}

fn encode_u32(value: u32, out: &mut Vec<u8>) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn encode_u64(value: u64, out: &mut Vec<u8>) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn encode_f32(value: f32, out: &mut Vec<u8>) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_u32_into(value: u32, out: &mut [u8]) {
    out.copy_from_slice(&value.to_le_bytes());
}
