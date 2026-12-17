#[cfg(not(target_arch = "wasm32"))]
use bytemuck::{Pod, Zeroable};
use std::{cmp::Ordering, mem::size_of, num::NonZeroUsize, sync::Arc};

#[cfg(any(
    feature = "icons-outlined",
    feature = "icons-filled",
    feature = "icons-twotone",
    feature = "icons-loader"
))]
mod builtin;
#[cfg(any(
    feature = "icons-outlined",
    feature = "icons-filled",
    feature = "icons-twotone",
    feature = "icons-loader"
))]
pub use builtin::resolve_builtin_icon_glyph;

use crate::pack_format::{check_icon_node_depth, next_block_offset};
use crate::xml::{is_qname, push_attribute};
use lru::LruCache;
use lz4_flex::block::{compress, decompress_into};
use rapidhash::v3::{DEFAULT_RAPID_SECRETS, RapidSecrets, rapidhash_v3_seeded};
use rs_html::encode_text_to_string;
use serde::Deserialize;
use smallvec::SmallVec;
use thiserror::Error;
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout,
    byteorder::little_endian::{U16, U32, U64},
};

const ICON_PACK_MAGIC: [u8; 4] = *b"UIPK";
const ICON_PACK_VERSION: u16 = 1;
const ICON_PACK_CODEC_LZ4: u8 = 1;
const ICON_PACK_PRIMARY_SECRETS: RapidSecrets = DEFAULT_RAPID_SECRETS;
const ICON_PACK_GUARD_SECRETS: RapidSecrets = RapidSecrets::seed(0x9e37_79b9_7f4a_7c15);

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawIconPackHeader {
    magic: [u8; 4],
    version: U16,
    flags: U16,
    icon_count: U32,
    block_count: U32,
    lookup_offset: U64,
    block_index_offset: U64,
    payload_offset: U64,
}

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawIconPackLookupEntry {
    name_hash: U64,
    icon_id: U32,
    block_id: U32,
    slot_in_block: u8,
    variant: u8,
    flags: U16,
    reserved: U32,
}

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawIconPackBlockEntry {
    first_icon_id: U32,
    icon_count: u8,
    codec: u8,
    flags: U16,
    compressed_offset: U32,
    compressed_len: U32,
    raw_len: U32,
}

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawDecodedIconMeta {
    icon_id: U32,
    payload_offset: U32,
    payload_len: U32,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, FromBytes, Immutable, KnownLayout, Pod, Zeroable)]
#[repr(C)]
struct MmapIconPackHeader {
    magic: [u8; 4],
    version: [u8; 2],
    flags: [u8; 2],
    icon_count: [u8; 4],
    block_count: [u8; 4],
    lookup_offset: [u8; 8],
    block_index_offset: [u8; 8],
    payload_offset: [u8; 8],
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, FromBytes, Immutable, KnownLayout, Pod, Zeroable)]
#[repr(C)]
struct MmapIconPackLookupEntry {
    name_hash: [u8; 8],
    icon_id: [u8; 4],
    block_id: [u8; 4],
    slot_in_block: u8,
    variant: u8,
    flags: [u8; 2],
    reserved: [u8; 4],
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, FromBytes, Immutable, KnownLayout, Pod, Zeroable)]
#[repr(C)]
struct MmapIconPackBlockEntry {
    first_icon_id: [u8; 4],
    icon_count: u8,
    codec: u8,
    flags: [u8; 2],
    compressed_offset: [u8; 4],
    compressed_len: [u8; 4],
    raw_len: [u8; 4],
}

#[derive(Debug, Error)]
pub enum IconPackError {
    #[error("uncompressed pack blocks may contain at most 16 MiB")]
    BlockTooLarge,
    #[error("icon pack io failed: {0}")]
    Io(#[from] std::io::Error),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("icon pack file mapping failed: {0}")]
    Mmap(#[from] rs_mmap::MmapError),
    #[error("icon pack manifest json is invalid: {0}")]
    ManifestJson(String),
    #[error("icon pack manifest version {0} is unsupported")]
    UnsupportedManifestVersion(u32),
    #[error("icon pack magic is invalid")]
    InvalidMagic,
    #[error("icon pack version {0} is unsupported")]
    UnsupportedPackVersion(u16),
    #[error("icon pack bytes are truncated")]
    Truncated,
    #[error("icon pack offset is out of range")]
    OutOfRange,
    #[error("icon pack codec {0} is unsupported")]
    UnsupportedCodec(u8),
    #[error("icon `{name}` variant `{variant}` is missing")]
    MissingIcon { name: String, variant: String },
    #[error("icon pack block decode failed: {0}")]
    BlockDecode(String),
    #[error("icon pack block decompression failed: {0}")]
    BlockDecompress(String),
    #[error("icon glyph payload is invalid: {0}")]
    InvalidGlyph(String),
    #[error("icon manifest field is invalid: {0}")]
    InvalidManifest(&'static str),
    #[error("builtin icon pack initialization failed: {0}")]
    BuiltinInit(String),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum IconGlyphVariant {
    #[default]
    Outlined,
    Filled,
    TwoTone,
    Loader,
}

impl IconGlyphVariant {
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Outlined => 0,
            Self::Filled => 1,
            Self::TwoTone => 2,
            Self::Loader => 3,
        }
    }

    pub fn from_u8(value: u8) -> Result<Self, IconPackError> {
        match value {
            0 => Ok(Self::Outlined),
            1 => Ok(Self::Filled),
            2 => Ok(Self::TwoTone),
            3 => Ok(Self::Loader),
            _ => Err(IconPackError::InvalidGlyph("invalid variant".to_string())),
        }
    }

    pub fn from_manifest(value: &str) -> Result<Self, IconPackError> {
        match value.trim() {
            "outlined" => Ok(Self::Outlined),
            "filled" => Ok(Self::Filled),
            "twotone" => Ok(Self::TwoTone),
            "loader" => Ok(Self::Loader),
            _ => Err(IconPackError::InvalidManifest("variant")),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Outlined => "outlined",
            Self::Filled => "filled",
            Self::TwoTone => "twotone",
            Self::Loader => "loader",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconGlyphMarkupCfg {
    pub include_xmlns: bool,
    pub emit_default_size: bool,
    pub emit_default_fill: bool,
    pub emit_default_focusable: bool,
}

impl IconGlyphMarkupCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            include_xmlns: false,
            emit_default_size: true,
            emit_default_fill: true,
            emit_default_focusable: true,
        }
    }

    #[must_use]
    pub const fn with_xmlns(mut self, include_xmlns: bool) -> Self {
        self.include_xmlns = include_xmlns;
        self
    }

    #[must_use]
    pub const fn with_default_size(mut self, emit_default_size: bool) -> Self {
        self.emit_default_size = emit_default_size;
        self
    }

    #[must_use]
    pub const fn with_default_fill(mut self, emit_default_fill: bool) -> Self {
        self.emit_default_fill = emit_default_fill;
        self
    }

    #[must_use]
    pub const fn with_default_focusable(mut self, emit_default_focusable: bool) -> Self {
        self.emit_default_focusable = emit_default_focusable;
        self
    }
}

impl Default for IconGlyphMarkupCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IconAttrPair {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IconPathArtifact {
    pub d: String,
    pub attrs: SmallVec<[IconAttrPair; 4]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IconNodeArtifact {
    pub tag: String,
    pub attrs: SmallVec<[IconAttrPair; 4]>,
    pub children: Vec<IconNodeArtifact>,
    pub text: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IconLayerData {
    Paths(SmallVec<[IconPathArtifact; 4]>),
    Nodes(SmallVec<[IconNodeArtifact; 2]>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackedIconLayer {
    pub name: String,
    pub data: IconLayerData,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PackedIconGlyph {
    pub name: String,
    pub variant: IconGlyphVariant,
    pub view_box: [f32; 4],
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub svg_attrs: SmallVec<[IconAttrPair; 4]>,
    pub layers: SmallVec<[PackedIconLayer; 2]>,
}

/// Renders a glyph, returning an empty string if it contains a malformed XML name.
/// Use [`try_render_packed_icon_markup`] to inspect the error.
#[must_use]
pub fn render_packed_icon_markup(glyph: &PackedIconGlyph, cfg: IconGlyphMarkupCfg) -> String {
    try_render_packed_icon_markup(glyph, cfg).unwrap_or_default()
}

/// Renders a glyph after checking its custom attribute and element names.
pub fn try_render_packed_icon_markup(
    glyph: &PackedIconGlyph,
    cfg: IconGlyphMarkupCfg,
) -> Result<String, IconPackError> {
    let mut out = String::new();
    out.push_str("<svg");
    if cfg.include_xmlns {
        push_attribute(&mut out, "xmlns", "http://www.w3.org/2000/svg");
        push_attribute(&mut out, "xmlns:xlink", "http://www.w3.org/1999/xlink");
    }
    push_attribute(
        &mut out,
        "viewBox",
        &format!(
            "{} {} {} {}",
            crate::format_num(glyph.view_box[0], 3),
            crate::format_num(glyph.view_box[1], 3),
            crate::format_num(glyph.view_box[2], 3),
            crate::format_num(glyph.view_box[3], 3),
        ),
    );

    let has_width = glyph.svg_attrs.iter().any(|attr| attr.name == "width");
    let has_height = glyph.svg_attrs.iter().any(|attr| attr.name == "height");
    let has_fill = glyph.svg_attrs.iter().any(|attr| attr.name == "fill");
    let has_focusable = glyph.svg_attrs.iter().any(|attr| attr.name == "focusable");

    if !has_width {
        if let Some(width) = glyph.width {
            push_attribute(&mut out, "width", &crate::format_num(width, 3));
        } else if cfg.emit_default_size {
            push_attribute(&mut out, "width", "1em");
        }
    }
    if !has_height {
        if let Some(height) = glyph.height {
            push_attribute(&mut out, "height", &crate::format_num(height, 3));
        } else if cfg.emit_default_size {
            push_attribute(&mut out, "height", "1em");
        }
    }
    if !has_fill && cfg.emit_default_fill {
        push_attribute(&mut out, "fill", "currentColor");
    }
    if !has_focusable && cfg.emit_default_focusable {
        push_attribute(&mut out, "focusable", "false");
    }

    let reserved: &[&str] = if cfg.include_xmlns {
        &["viewBox", "xmlns", "xmlns:xlink"]
    } else {
        &["viewBox"]
    };
    push_icon_attrs(&mut out, &glyph.svg_attrs, reserved)?;

    out.push('>');
    for layer in &glyph.layers {
        render_packed_icon_layer(layer, glyph.layers.len() > 1, &mut out)?;
    }
    out.push_str("</svg>");
    Ok(out)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconPackHeader {
    pub version: u16,
    pub flags: u16,
    pub icon_count: u32,
    pub block_count: u32,
    pub lookup_offset: u64,
    pub block_index_offset: u64,
    pub payload_offset: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconPackLookupEntry {
    pub name_hash: u64,
    pub name_guard: u32,
    pub icon_id: u32,
    pub block_id: u32,
    pub slot_in_block: u8,
    pub variant: u8,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconPackBlockEntry {
    pub first_icon_id: u32,
    pub icon_count: u8,
    pub codec: u8,
    pub flags: u16,
    pub compressed_offset: u32,
    pub compressed_len: u32,
    pub raw_len: u32,
}

impl From<RawIconPackHeader> for IconPackHeader {
    fn from(value: RawIconPackHeader) -> Self {
        Self {
            version: value.version.get(),
            flags: value.flags.get(),
            icon_count: value.icon_count.get(),
            block_count: value.block_count.get(),
            lookup_offset: value.lookup_offset.get(),
            block_index_offset: value.block_index_offset.get(),
            payload_offset: value.payload_offset.get(),
        }
    }
}

impl IconPackHeader {
    fn to_raw(self) -> RawIconPackHeader {
        RawIconPackHeader {
            magic: ICON_PACK_MAGIC,
            version: U16::new(self.version),
            flags: U16::new(self.flags),
            icon_count: U32::new(self.icon_count),
            block_count: U32::new(self.block_count),
            lookup_offset: U64::new(self.lookup_offset),
            block_index_offset: U64::new(self.block_index_offset),
            payload_offset: U64::new(self.payload_offset),
        }
    }
}

impl From<RawIconPackLookupEntry> for IconPackLookupEntry {
    fn from(value: RawIconPackLookupEntry) -> Self {
        Self {
            name_hash: value.name_hash.get(),
            name_guard: value.reserved.get(),
            icon_id: value.icon_id.get(),
            block_id: value.block_id.get(),
            slot_in_block: value.slot_in_block,
            variant: value.variant,
            flags: value.flags.get(),
        }
    }
}

impl IconPackLookupEntry {
    fn to_raw(self) -> RawIconPackLookupEntry {
        RawIconPackLookupEntry {
            name_hash: U64::new(self.name_hash),
            reserved: U32::new(self.name_guard),
            icon_id: U32::new(self.icon_id),
            block_id: U32::new(self.block_id),
            slot_in_block: self.slot_in_block,
            variant: self.variant,
            flags: U16::new(self.flags),
        }
    }
}

impl From<RawIconPackBlockEntry> for IconPackBlockEntry {
    fn from(value: RawIconPackBlockEntry) -> Self {
        Self {
            first_icon_id: value.first_icon_id.get(),
            icon_count: value.icon_count,
            codec: value.codec,
            flags: value.flags.get(),
            compressed_offset: value.compressed_offset.get(),
            compressed_len: value.compressed_len.get(),
            raw_len: value.raw_len.get(),
        }
    }
}

impl IconPackBlockEntry {
    fn to_raw(self) -> RawIconPackBlockEntry {
        RawIconPackBlockEntry {
            first_icon_id: U32::new(self.first_icon_id),
            icon_count: self.icon_count,
            codec: self.codec,
            flags: U16::new(self.flags),
            compressed_offset: U32::new(self.compressed_offset),
            compressed_len: U32::new(self.compressed_len),
            raw_len: U32::new(self.raw_len),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IconPackArtifact {
    pub bytes: Vec<u8>,
    pub header: IconPackHeader,
    pub lookup_len: usize,
    pub block_len: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconPackBuildCfg {
    pub block_size: usize,
}

impl IconPackBuildCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self { block_size: 8 }
    }

    #[must_use]
    pub const fn with_block_size(mut self, block_size: usize) -> Self {
        self.block_size = block_size;
        self
    }
}

impl Default for IconPackBuildCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct IconPackRuntimeCfg {
    pub block_cache_capacity: usize,
}

impl IconPackRuntimeCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            block_cache_capacity: 0,
        }
    }

    #[must_use]
    pub const fn with_block_cache_capacity(mut self, block_cache_capacity: usize) -> Self {
        self.block_cache_capacity = block_cache_capacity;
        self
    }
}

#[derive(Clone, Debug)]
enum IconPackBytes {
    Shared(Arc<[u8]>),
    #[cfg(not(target_arch = "wasm32"))]
    Mapped(rs_mmap::ReadOnlyMmap),
}

impl IconPackBytes {
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Shared(bytes) => bytes,
            #[cfg(not(target_arch = "wasm32"))]
            Self::Mapped(bytes) => bytes.as_slice(),
        }
    }
}

#[derive(Clone, Debug)]
struct CachedBlock {
    bytes: Arc<[u8]>,
    metas: SmallVec<[DecodedIconMeta; 8]>,
    payload_offset: usize,
}

impl CachedBlock {
    fn icon_bytes(&self, slot_in_block: usize) -> Result<&[u8], IconPackError> {
        let meta = self
            .metas
            .get(slot_in_block)
            .ok_or_else(|| IconPackError::BlockDecode("slot out of range".to_string()))?;
        let start = self
            .payload_offset
            .checked_add(meta.payload_offset as usize)
            .ok_or(IconPackError::OutOfRange)?;
        let end = start
            .checked_add(meta.payload_len as usize)
            .ok_or(IconPackError::OutOfRange)?;
        self.bytes.get(start..end).ok_or(IconPackError::OutOfRange)
    }
}

#[derive(Debug)]
pub struct IconPackRuntime {
    bytes: IconPackBytes,
    header: IconPackHeader,
    lookup: Vec<IconPackLookupEntry>,
    blocks: Vec<IconPackBlockEntry>,
    scratch: Vec<u8>,
    block_cache: Option<LruCache<u32, CachedBlock>>,
}

impl IconPackRuntime {
    pub fn from_bytes(bytes: Arc<[u8]>) -> Result<Self, IconPackError> {
        Self::from_bytes_with_cfg(bytes, IconPackRuntimeCfg::default())
    }

    pub fn from_bytes_with_cfg(
        bytes: Arc<[u8]>,
        cfg: IconPackRuntimeCfg,
    ) -> Result<Self, IconPackError> {
        Self::from_backing(IconPackBytes::Shared(bytes), cfg)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap_file(path: impl AsRef<std::path::Path>) -> Result<Self, IconPackError> {
        Self::from_mmap_file_with_cfg(path, IconPackRuntimeCfg::default())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap(mmap: rs_mmap::ReadOnlyMmap) -> Result<Self, IconPackError> {
        Self::from_mmap_with_cfg(mmap, IconPackRuntimeCfg::default())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap_file_with_cfg(
        path: impl AsRef<std::path::Path>,
        cfg: IconPackRuntimeCfg,
    ) -> Result<Self, IconPackError> {
        let mmap = rs_mmap::ReadOnlyMmap::open(path)?;
        Self::from_mmap_with_cfg(mmap, cfg)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap_with_cfg(
        mmap: rs_mmap::ReadOnlyMmap,
        cfg: IconPackRuntimeCfg,
    ) -> Result<Self, IconPackError> {
        Self::from_backing(IconPackBytes::Mapped(mmap), cfg)
    }

    fn from_backing(bytes: IconPackBytes, cfg: IconPackRuntimeCfg) -> Result<Self, IconPackError> {
        let (header, lookup, blocks) = match &bytes {
            IconPackBytes::Shared(shared) => {
                let bytes_slice = shared.as_ref();
                let header = decode_header(bytes_slice)?;
                let lookup = decode_lookup_entries(
                    bytes_slice,
                    usize::try_from(header.lookup_offset).map_err(|_| IconPackError::OutOfRange)?,
                    header.icon_count as usize,
                )?;
                let blocks = decode_block_entries(
                    bytes_slice,
                    usize::try_from(header.block_index_offset)
                        .map_err(|_| IconPackError::OutOfRange)?,
                    header.block_count as usize,
                )?;
                (header, lookup, blocks)
            }
            #[cfg(not(target_arch = "wasm32"))]
            IconPackBytes::Mapped(mapped) => {
                let header = decode_mapped_header(mapped)?;
                let lookup = decode_mapped_lookup_entries(
                    mapped,
                    usize::try_from(header.lookup_offset).map_err(|_| IconPackError::OutOfRange)?,
                    header.icon_count as usize,
                )?;
                let blocks = decode_mapped_block_entries(
                    mapped,
                    usize::try_from(header.block_index_offset)
                        .map_err(|_| IconPackError::OutOfRange)?,
                    header.block_count as usize,
                )?;
                (header, lookup, blocks)
            }
        };
        let block_cache = if cfg.block_cache_capacity == 0 {
            None
        } else {
            Some(LruCache::new(
                NonZeroUsize::new(cfg.block_cache_capacity)
                    .ok_or(IconPackError::InvalidManifest("block_cache_capacity"))?,
            ))
        };

        Ok(Self {
            bytes,
            header,
            lookup,
            blocks,
            scratch: Vec::new(),
            block_cache,
        })
    }

    #[must_use]
    pub const fn header(&self) -> IconPackHeader {
        self.header
    }

    #[must_use]
    pub fn cached_block_count(&self) -> usize {
        self.block_cache.as_ref().map_or(0, LruCache::len)
    }

    fn lookup_bucket_bounds(&self, index: usize, name_hash: u64, variant: u8) -> (usize, usize) {
        let mut start = index;
        while start > 0 && compare_lookup_key(&self.lookup[start - 1], name_hash, variant).is_eq() {
            start -= 1;
        }
        let mut end = index + 1;
        while end < self.lookup.len()
            && compare_lookup_key(&self.lookup[end], name_hash, variant).is_eq()
        {
            end += 1;
        }
        (start, end)
    }

    pub fn resolve_glyph(
        &mut self,
        name: &str,
        variant: IconGlyphVariant,
    ) -> Result<PackedIconGlyph, IconPackError> {
        let name_hash = hash_icon_name(name);
        let name_guard = hash_icon_name_guard(name);
        let index = self
            .lookup
            .binary_search_by(|entry| compare_lookup_key(entry, name_hash, variant.as_u8()))
            .map_err(|_| IconPackError::MissingIcon {
                name: name.to_string(),
                variant: variant.as_str().to_string(),
            })?;
        let (start, end) = self.lookup_bucket_bounds(index, name_hash, variant.as_u8());
        for prefer_guard in [true, false] {
            for bucket_index in start..end {
                let lookup = self.lookup[bucket_index];
                if prefer_guard && lookup.name_guard != name_guard {
                    continue;
                }
                if !prefer_guard && lookup.name_guard == name_guard {
                    continue;
                }
                let block = self
                    .blocks
                    .get(lookup.block_id as usize)
                    .copied()
                    .ok_or(IconPackError::OutOfRange)?;
                let icon_bytes = if self.block_cache.is_some() {
                    let block_id = lookup.block_id;
                    let needs_insert = self
                        .block_cache
                        .as_ref()
                        .is_some_and(|cache| !cache.contains(&block_id));
                    if needs_insert {
                        let cached = self.decode_cached_block(&block)?;
                        if let Some(cache) = &mut self.block_cache {
                            cache.put(block_id, cached);
                        }
                    }
                    let cache = self.block_cache.as_mut().ok_or(IconPackError::OutOfRange)?;
                    let cached = cache.get(&block_id).ok_or(IconPackError::OutOfRange)?;
                    cached.icon_bytes(lookup.slot_in_block as usize)?
                } else {
                    self.decode_icon_payload(&block, lookup.slot_in_block as usize)?
                };
                let glyph = decode_packed_icon(icon_bytes)?;
                if glyph.name == name && glyph.variant == variant {
                    return Ok(glyph);
                }
            }
        }
        Err(IconPackError::MissingIcon {
            name: name.to_string(),
            variant: variant.as_str().to_string(),
        })
    }

    fn decode_cached_block(
        &mut self,
        block: &IconPackBlockEntry,
    ) -> Result<CachedBlock, IconPackError> {
        self.decode_block_into_scratch(block)?;
        let decoded = decode_block_payload(&self.scratch)?;
        Ok(CachedBlock {
            bytes: Arc::<[u8]>::from(self.scratch.as_slice()),
            metas: decoded.metas,
            payload_offset: decoded.payload_offset,
        })
    }

    fn decode_icon_payload<'a>(
        &'a mut self,
        block: &IconPackBlockEntry,
        slot_in_block: usize,
    ) -> Result<&'a [u8], IconPackError> {
        self.decode_block_into_scratch(block)?;
        let decoded = decode_block_payload(&self.scratch)?;
        let meta = decoded
            .metas
            .get(slot_in_block)
            .ok_or_else(|| IconPackError::BlockDecode("slot out of range".to_string()))?;
        let start = decoded
            .payload_offset
            .checked_add(meta.payload_offset as usize)
            .ok_or(IconPackError::OutOfRange)?;
        let end = start
            .checked_add(meta.payload_len as usize)
            .ok_or(IconPackError::OutOfRange)?;
        self.scratch
            .get(start..end)
            .ok_or(IconPackError::OutOfRange)
    }

    fn decode_block_into_scratch(
        &mut self,
        block: &IconPackBlockEntry,
    ) -> Result<(), IconPackError> {
        if block.codec != ICON_PACK_CODEC_LZ4 {
            return Err(IconPackError::UnsupportedCodec(block.codec));
        }
        let payload_start = self
            .header
            .payload_offset
            .checked_add(u64::from(block.compressed_offset))
            .and_then(|offset| usize::try_from(offset).ok())
            .ok_or(IconPackError::OutOfRange)?;
        let payload_end = payload_start
            .checked_add(block.compressed_len as usize)
            .ok_or(IconPackError::OutOfRange)?;
        let compressed = self
            .bytes
            .as_slice()
            .get(payload_start..payload_end)
            .ok_or(IconPackError::OutOfRange)?;

        if block.raw_len as usize > crate::MAX_PACK_BLOCK_BYTES {
            return Err(IconPackError::BlockTooLarge);
        }
        self.scratch.clear();
        self.scratch.resize(block.raw_len as usize, 0);
        let decoded_len = decompress_into(compressed, &mut self.scratch)
            .map_err(|error| IconPackError::BlockDecompress(error.to_string()))?;
        if decoded_len != self.scratch.len() {
            return Err(IconPackError::BlockDecode(
                "decoded block length mismatch".into(),
            ));
        }
        Ok(())
    }
}

pub fn build_icon_pack_from_manifest_bytes(
    manifest_bytes: &[u8],
    cfg: IconPackBuildCfg,
) -> Result<IconPackArtifact, IconPackError> {
    let manifest: IconManifest =
        rs_json::from_slice_with_limits(manifest_bytes, crate::pack_format::manifest_limits())
            .map_err(|error| IconPackError::ManifestJson(error.to_string()))?;
    build_icon_pack_from_manifest(&manifest, cfg)
}

pub fn build_icon_pack_from_manifest(
    manifest: &IconManifest,
    cfg: IconPackBuildCfg,
) -> Result<IconPackArtifact, IconPackError> {
    if manifest.version != 1 {
        return Err(IconPackError::UnsupportedManifestVersion(manifest.version));
    }
    if cfg.block_size == 0 || cfg.block_size > u8::MAX as usize {
        return Err(IconPackError::InvalidManifest("block_size"));
    }

    let mut glyphs = manifest
        .icons
        .iter()
        .map(PackedIconGlyph::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    glyphs.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.variant.as_u8().cmp(&right.variant.as_u8()))
    });

    if glyphs
        .windows(2)
        .any(|pair| pair[0].name == pair[1].name && pair[0].variant == pair[1].variant)
    {
        return Err(IconPackError::InvalidManifest(
            "duplicate icon name and variant",
        ));
    }

    let mut lookup = Vec::with_capacity(glyphs.len());
    let mut blocks = Vec::new();
    let mut compressed_blocks = Vec::new();
    crate::pack_format::for_each_block(
        &glyphs,
        cfg.block_size,
        |block_id, chunk| {
            let mut entries = Vec::with_capacity(chunk.len());
            let mut raw = Vec::new();
            encode_u16(checked_u16(chunk.len(), "icon block length")?, &mut raw);
            encode_u16(0, &mut raw);

            let meta_start = raw.len();
            raw.resize(
                meta_start + chunk.len() * size_of::<RawDecodedIconMeta>(),
                0,
            );

            let mut metas = Vec::with_capacity(chunk.len());
            let payload_base = raw.len();
            for (slot, glyph) in chunk.iter().enumerate() {
                let icon_id = checked_u32(block_id * cfg.block_size + slot, "icon id")?;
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
                let offset = meta_start + index * size_of::<RawDecodedIconMeta>();
                let raw_meta = RawDecodedIconMeta {
                    icon_id: U32::new(meta.0),
                    payload_offset: U32::new(meta.1),
                    payload_len: U32::new(meta.2),
                };
                raw[offset..offset + size_of::<RawDecodedIconMeta>()]
                    .copy_from_slice(raw_meta.as_bytes());
            }

            if raw.len() > crate::MAX_PACK_BLOCK_BYTES {
                return Err(IconPackError::BlockTooLarge);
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
            Ok::<_, IconPackError>((entries, block, compressed))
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

    let header_len = size_of::<RawIconPackHeader>();
    let lookup_offset = header_len as u64;
    let lookup_bytes_len = lookup.len() * size_of::<RawIconPackLookupEntry>();
    let block_index_offset = lookup_offset + lookup_bytes_len as u64;
    let block_bytes_len = blocks.len() * size_of::<RawIconPackBlockEntry>();
    let payload_offset = block_index_offset + block_bytes_len as u64;

    let mut running_payload_offset = 0u64;
    for block in &mut blocks {
        block.compressed_offset =
            next_block_offset(&mut running_payload_offset, block.compressed_len)
                .map_err(|_| IconPackError::OutOfRange)?;
    }

    let header = IconPackHeader {
        version: ICON_PACK_VERSION,
        flags: 0,
        icon_count: checked_u32(glyphs.len(), "icon count")?,
        block_count: checked_u32(blocks.len(), "block count")?,
        lookup_offset,
        block_index_offset,
        payload_offset,
    };

    let capacity = usize::try_from(payload_offset + running_payload_offset)
        .map_err(|_| IconPackError::OutOfRange)?;
    let mut bytes = Vec::with_capacity(capacity);
    encode_header(&header, &mut bytes);
    for entry in &lookup {
        encode_lookup_entry(entry, &mut bytes);
    }
    for entry in &blocks {
        encode_block_entry(entry, &mut bytes);
    }
    for payload in &compressed_blocks {
        bytes.extend_from_slice(payload);
    }

    Ok(IconPackArtifact {
        bytes,
        header,
        lookup_len: lookup.len(),
        block_len: blocks.len(),
    })
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct IconManifest {
    pub version: u32,
    pub stats: IconManifestStats,
    pub icons: Vec<IconManifestIcon>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct IconManifestStats {
    #[serde(rename = "iconCount")]
    pub icon_count: usize,
    #[serde(rename = "variantCounts")]
    pub variant_counts: serde_json::Map<String, serde_json::Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct IconManifestIcon {
    pub name: String,
    pub variant: String,
    #[serde(rename = "viewBox")]
    pub view_box: [f32; 4],
    pub layers: Vec<IconManifestLayer>,
    #[serde(default)]
    pub width: Option<f32>,
    #[serde(default)]
    pub height: Option<f32>,
    #[serde(default, rename = "svgAttrs")]
    pub svg_attrs: serde_json::Map<String, serde_json::Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct IconManifestLayer {
    pub name: String,
    #[serde(default)]
    pub paths: Vec<IconManifestPath>,
    #[serde(default)]
    pub nodes: Vec<IconManifestNode>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct IconManifestPath {
    pub d: String,
    #[serde(flatten)]
    pub attrs: serde_json::Map<String, serde_json::Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct IconManifestNode {
    pub tag: String,
    #[serde(default)]
    pub attrs: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    pub children: Vec<IconManifestNode>,
    #[serde(default)]
    pub text: Option<String>,
}

impl TryFrom<&IconManifestIcon> for PackedIconGlyph {
    type Error = IconPackError;

    fn try_from(value: &IconManifestIcon) -> Result<Self, Self::Error> {
        let variant = IconGlyphVariant::from_manifest(&value.variant)?;
        let svg_attrs = map_to_attr_pairs(&value.svg_attrs)?;
        let mut layers = SmallVec::<[PackedIconLayer; 2]>::new();
        for layer in &value.layers {
            if !layer.paths.is_empty() && !layer.nodes.is_empty() {
                return Err(IconPackError::InvalidManifest(
                    "a layer cannot contain both paths and nodes",
                ));
            }
            let data = if !layer.paths.is_empty() {
                let mut paths = SmallVec::<[IconPathArtifact; 4]>::new();
                for path in &layer.paths {
                    paths.push(IconPathArtifact {
                        d: path.d.clone(),
                        attrs: map_to_attr_pairs(&path.attrs)?,
                    });
                }
                IconLayerData::Paths(paths)
            } else {
                let mut nodes = SmallVec::<[IconNodeArtifact; 2]>::new();
                for node in &layer.nodes {
                    nodes.push(convert_node(node, 0)?);
                }
                IconLayerData::Nodes(nodes)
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

struct DecodedBlock<'a> {
    metas: SmallVec<[DecodedIconMeta; 8]>,
    payload_offset: usize,
    _bytes: &'a [u8],
}

#[derive(Clone, Copy, Debug)]
struct DecodedIconMeta {
    payload_offset: u32,
    payload_len: u32,
}

fn compare_lookup_key(entry: &IconPackLookupEntry, name_hash: u64, variant: u8) -> Ordering {
    entry
        .name_hash
        .cmp(&name_hash)
        .then_with(|| entry.variant.cmp(&variant))
}

fn push_icon_attrs(
    out: &mut String,
    attrs: &[IconAttrPair],
    reserved: &[&str],
) -> Result<(), IconPackError> {
    let mut emitted = std::collections::BTreeSet::new();
    for attr in attrs {
        let name = normalize_svg_attr_name(&attr.name);
        if !is_qname(name) {
            return Err(IconPackError::InvalidGlyph(
                "invalid XML attribute name".into(),
            ));
        }
        if reserved.contains(&name) || !emitted.insert(name) {
            return Err(IconPackError::InvalidGlyph(
                "duplicate XML attribute".into(),
            ));
        }
        push_attribute(out, name, &attr.value);
    }
    Ok(())
}

fn render_packed_icon_layer(
    layer: &PackedIconLayer,
    force_group: bool,
    out: &mut String,
) -> Result<(), IconPackError> {
    let layer_name = layer.name.as_str();
    let wrap_group = force_group || !layer_name.is_empty();
    if wrap_group {
        out.push_str("<g");
        if !layer_name.is_empty() {
            push_attribute(out, "data-icon-layer", layer_name);
        }
        out.push('>');
    }

    match &layer.data {
        IconLayerData::Paths(paths) => {
            for path in paths {
                out.push_str("<path");
                push_attribute(out, "d", path.d.as_str());
                push_icon_attrs(out, &path.attrs, &["d"])?;
                out.push_str("/>");
            }
        }
        IconLayerData::Nodes(nodes) => {
            for node in nodes {
                render_packed_icon_node(node, out)?;
            }
        }
    }

    if wrap_group {
        out.push_str("</g>");
    }
    Ok(())
}

fn render_packed_icon_node(node: &IconNodeArtifact, out: &mut String) -> Result<(), IconPackError> {
    if !is_qname(&node.tag) {
        return Err(IconPackError::InvalidGlyph(
            "invalid XML element name".into(),
        ));
    }
    out.push('<');
    out.push_str(node.tag.as_str());
    push_icon_attrs(out, &node.attrs, &[])?;
    let has_text = node.text.as_ref().is_some_and(|text| !text.is_empty());
    let has_children = !node.children.is_empty();
    if !has_text && !has_children {
        out.push_str("/>");
        return Ok(());
    }

    out.push('>');
    if let Some(text) = &node.text {
        encode_text_to_string(text, out);
    }
    for child in &node.children {
        render_packed_icon_node(child, out)?;
    }
    out.push_str("</");
    out.push_str(node.tag.as_str());
    out.push('>');
    Ok(())
}

fn normalize_svg_attr_name(name: &str) -> &str {
    match name {
        "ariaLabel" => "aria-label",
        "ariaHidden" => "aria-hidden",
        "className" => "class",
        "clipPath" => "clip-path",
        "clipRule" => "clip-rule",
        "colorInterpolationFilters" => "color-interpolation-filters",
        "fillOpacity" => "fill-opacity",
        "fillRule" => "fill-rule",
        "fontSize" => "font-size",
        "stopColor" => "stop-color",
        "stopOpacity" => "stop-opacity",
        "strokeDasharray" => "stroke-dasharray",
        "strokeDashoffset" => "stroke-dashoffset",
        "strokeLinecap" => "stroke-linecap",
        "strokeLinejoin" => "stroke-linejoin",
        "strokeOpacity" => "stroke-opacity",
        "strokeWidth" => "stroke-width",
        "tabIndex" => "tabindex",
        "textAnchor" => "text-anchor",
        _ => name,
    }
}

fn hash_icon_name(name: &str) -> u64 {
    rapidhash_v3_seeded(name.as_bytes(), &ICON_PACK_PRIMARY_SECRETS)
}

fn hash_icon_name_guard(name: &str) -> u32 {
    let hash = rapidhash_v3_seeded(name.as_bytes(), &ICON_PACK_GUARD_SECRETS);
    let bytes = hash.to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn convert_node(node: &IconManifestNode, depth: usize) -> Result<IconNodeArtifact, IconPackError> {
    check_icon_node_depth(depth).map_err(IconPackError::InvalidManifest)?;
    let mut children = Vec::new();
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

fn map_to_attr_pairs(
    map: &serde_json::Map<String, serde_json::Value>,
) -> Result<SmallVec<[IconAttrPair; 4]>, IconPackError> {
    let mut attrs = SmallVec::<[IconAttrPair; 4]>::with_capacity(map.len());
    for (name, value) in map {
        // Strings are literal SVG attribute values, without JSON quoting.
        let value = match value {
            serde_json::Value::String(text) => text.clone(),
            other => rs_json::to_string(other)
                .map_err(|error| IconPackError::ManifestJson(error.to_string()))?,
        };
        attrs.push(IconAttrPair {
            name: name.clone(),
            value,
        });
    }
    attrs.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(attrs)
}

fn encode_header(header: &IconPackHeader, out: &mut Vec<u8>) {
    out.extend_from_slice(header.to_raw().as_bytes());
}

fn decode_header(bytes: &[u8]) -> Result<IconPackHeader, IconPackError> {
    if bytes.len() < size_of::<RawIconPackHeader>() {
        return Err(IconPackError::Truncated);
    }
    let raw = RawIconPackHeader::ref_from_bytes(&bytes[..size_of::<RawIconPackHeader>()])
        .map_err(|_| IconPackError::Truncated)?;
    if raw.magic != ICON_PACK_MAGIC {
        return Err(IconPackError::InvalidMagic);
    }
    let version = raw.version.get();
    if version != ICON_PACK_VERSION {
        return Err(IconPackError::UnsupportedPackVersion(version));
    }
    Ok((*raw).into())
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_mapped_header(mmap: &rs_mmap::ReadOnlyMmap) -> Result<IconPackHeader, IconPackError> {
    let header_slice = mmap.slice(0..size_of::<MmapIconPackHeader>())?;
    let raw = header_slice.view::<MmapIconPackHeader>()?;
    if raw.magic != ICON_PACK_MAGIC {
        return Err(IconPackError::InvalidMagic);
    }
    let version = u16::from_le_bytes(raw.version);
    if version != ICON_PACK_VERSION {
        return Err(IconPackError::UnsupportedPackVersion(version));
    }
    Ok(IconPackHeader {
        version,
        flags: u16::from_le_bytes(raw.flags),
        icon_count: u32::from_le_bytes(raw.icon_count),
        block_count: u32::from_le_bytes(raw.block_count),
        lookup_offset: u64::from_le_bytes(raw.lookup_offset),
        block_index_offset: u64::from_le_bytes(raw.block_index_offset),
        payload_offset: u64::from_le_bytes(raw.payload_offset),
    })
}

fn encode_lookup_entry(entry: &IconPackLookupEntry, out: &mut Vec<u8>) {
    out.extend_from_slice(entry.to_raw().as_bytes());
}

fn decode_lookup_entries(
    bytes: &[u8],
    start: usize,
    count: usize,
) -> Result<Vec<IconPackLookupEntry>, IconPackError> {
    let entry_len = size_of::<RawIconPackLookupEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(IconPackError::OutOfRange)?,
        )
        .ok_or(IconPackError::OutOfRange)?;
    let slice = bytes.get(start..end).ok_or(IconPackError::OutOfRange)?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let offset = index * entry_len;
        let raw = RawIconPackLookupEntry::ref_from_bytes(&slice[offset..offset + entry_len])
            .map_err(|_| IconPackError::Truncated)?;
        out.push((*raw).into());
    }
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_mapped_lookup_entries(
    mmap: &rs_mmap::ReadOnlyMmap,
    start: usize,
    count: usize,
) -> Result<Vec<IconPackLookupEntry>, IconPackError> {
    let entry_len = size_of::<MmapIconPackLookupEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(IconPackError::OutOfRange)?,
        )
        .ok_or(IconPackError::OutOfRange)?;
    let entries_slice = mmap.slice(start..end)?;
    let raw_entries = entries_slice.view_slice::<MmapIconPackLookupEntry>()?;
    Ok(raw_entries
        .iter()
        .map(|raw| IconPackLookupEntry {
            name_hash: u64::from_le_bytes(raw.name_hash),
            name_guard: u32::from_le_bytes(raw.reserved),
            icon_id: u32::from_le_bytes(raw.icon_id),
            block_id: u32::from_le_bytes(raw.block_id),
            slot_in_block: raw.slot_in_block,
            variant: raw.variant,
            flags: u16::from_le_bytes(raw.flags),
        })
        .collect())
}

fn encode_block_entry(entry: &IconPackBlockEntry, out: &mut Vec<u8>) {
    out.extend_from_slice(entry.to_raw().as_bytes());
}

fn decode_block_entries(
    bytes: &[u8],
    start: usize,
    count: usize,
) -> Result<Vec<IconPackBlockEntry>, IconPackError> {
    let entry_len = size_of::<RawIconPackBlockEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(IconPackError::OutOfRange)?,
        )
        .ok_or(IconPackError::OutOfRange)?;
    let slice = bytes.get(start..end).ok_or(IconPackError::OutOfRange)?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let offset = index * entry_len;
        let raw = RawIconPackBlockEntry::ref_from_bytes(&slice[offset..offset + entry_len])
            .map_err(|_| IconPackError::Truncated)?;
        out.push((*raw).into());
    }
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_mapped_block_entries(
    mmap: &rs_mmap::ReadOnlyMmap,
    start: usize,
    count: usize,
) -> Result<Vec<IconPackBlockEntry>, IconPackError> {
    let entry_len = size_of::<MmapIconPackBlockEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(IconPackError::OutOfRange)?,
        )
        .ok_or(IconPackError::OutOfRange)?;
    let entries_slice = mmap.slice(start..end)?;
    let raw_entries = entries_slice.view_slice::<MmapIconPackBlockEntry>()?;
    Ok(raw_entries
        .iter()
        .map(|raw| IconPackBlockEntry {
            first_icon_id: u32::from_le_bytes(raw.first_icon_id),
            icon_count: raw.icon_count,
            codec: raw.codec,
            flags: u16::from_le_bytes(raw.flags),
            compressed_offset: u32::from_le_bytes(raw.compressed_offset),
            compressed_len: u32::from_le_bytes(raw.compressed_len),
            raw_len: u32::from_le_bytes(raw.raw_len),
        })
        .collect())
}

fn decode_block_payload(bytes: &[u8]) -> Result<DecodedBlock<'_>, IconPackError> {
    if bytes.len() < 4 {
        return Err(IconPackError::BlockDecode("header truncated".to_string()));
    }
    let icon_count = read_u16(bytes, 0)? as usize;
    let meta_start = 4usize;
    let meta_len = icon_count
        .checked_mul(size_of::<RawDecodedIconMeta>())
        .ok_or_else(|| IconPackError::BlockDecode("meta length overflow".to_string()))?;
    let payload_start = meta_start
        .checked_add(meta_len)
        .ok_or_else(|| IconPackError::BlockDecode("payload start overflow".to_string()))?;
    if bytes.len() < payload_start {
        return Err(IconPackError::BlockDecode("payload truncated".to_string()));
    }
    let mut metas = SmallVec::<[DecodedIconMeta; 8]>::new();
    for index in 0..icon_count {
        let offset = meta_start + index * size_of::<RawDecodedIconMeta>();
        let raw = RawDecodedIconMeta::ref_from_bytes(
            &bytes[offset..offset + size_of::<RawDecodedIconMeta>()],
        )
        .map_err(|_| IconPackError::BlockDecode("meta truncated".to_string()))?;
        metas.push(DecodedIconMeta {
            payload_offset: raw.payload_offset.get(),
            payload_len: raw.payload_len.get(),
        });
    }
    Ok(DecodedBlock {
        metas,
        payload_offset: payload_start,
        _bytes: bytes,
    })
}

fn encode_packed_icon(icon: &PackedIconGlyph) -> Result<Vec<u8>, IconPackError> {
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
    encode_u16(checked_u16(icon.layers.len(), "layer count")?, &mut out);
    for layer in &icon.layers {
        encode_string(&layer.name, &mut out)?;
        match &layer.data {
            IconLayerData::Paths(paths) => {
                out.push(0);
                encode_u16(checked_u16(paths.len(), "path count")?, &mut out);
                for path in paths {
                    encode_string(&path.d, &mut out)?;
                    encode_attr_pairs(&path.attrs, &mut out)?;
                }
            }
            IconLayerData::Nodes(nodes) => {
                out.push(1);
                encode_u16(checked_u16(nodes.len(), "node count")?, &mut out);
                for node in nodes {
                    encode_node(node, &mut out, 0)?;
                }
            }
        }
    }
    Ok(out)
}

fn decode_packed_icon(bytes: &[u8]) -> Result<PackedIconGlyph, IconPackError> {
    let mut cursor = 0usize;
    let name = decode_string(bytes, &mut cursor)?;
    let variant = IconGlyphVariant::from_u8(read_u8(bytes, &mut cursor)?)?;
    let flags = read_u8(bytes, &mut cursor)?;
    let mut view_box = [0.0; 4];
    for value in &mut view_box {
        *value = read_f32(bytes, &mut cursor)?;
    }
    let width = if flags & 1 != 0 {
        Some(read_f32(bytes, &mut cursor)?)
    } else {
        None
    };
    let height = if flags & 2 != 0 {
        Some(read_f32(bytes, &mut cursor)?)
    } else {
        None
    };
    let svg_attrs = decode_attr_pairs(bytes, &mut cursor)?;
    let layer_count = read_u16_cursor(bytes, &mut cursor)? as usize;
    let mut layers = SmallVec::<[PackedIconLayer; 2]>::new();
    for _ in 0..layer_count {
        let layer_name = decode_string(bytes, &mut cursor)?;
        let kind = read_u8(bytes, &mut cursor)?;
        let item_count = read_u16_cursor(bytes, &mut cursor)? as usize;
        let data = match kind {
            0 => {
                let mut paths = SmallVec::<[IconPathArtifact; 4]>::new();
                for _ in 0..item_count {
                    let d = decode_string(bytes, &mut cursor)?;
                    let attrs = decode_attr_pairs(bytes, &mut cursor)?;
                    paths.push(IconPathArtifact { d, attrs });
                }
                IconLayerData::Paths(paths)
            }
            1 => {
                let mut nodes = SmallVec::<[IconNodeArtifact; 2]>::new();
                for _ in 0..item_count {
                    nodes.push(decode_node(bytes, &mut cursor, 0)?);
                }
                IconLayerData::Nodes(nodes)
            }
            _ => {
                return Err(IconPackError::InvalidGlyph(
                    "invalid layer kind".to_string(),
                ));
            }
        };
        layers.push(PackedIconLayer {
            name: layer_name,
            data,
        });
    }
    Ok(PackedIconGlyph {
        name,
        variant,
        view_box,
        width,
        height,
        svg_attrs,
        layers,
    })
}

fn encode_node(
    node: &IconNodeArtifact,
    out: &mut Vec<u8>,
    depth: usize,
) -> Result<(), IconPackError> {
    check_icon_node_depth(depth).map_err(IconPackError::InvalidManifest)?;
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

fn decode_node(
    bytes: &[u8],
    cursor: &mut usize,
    depth: usize,
) -> Result<IconNodeArtifact, IconPackError> {
    check_icon_node_depth(depth).map_err(|reason| IconPackError::BlockDecode(reason.into()))?;
    let tag = decode_string(bytes, cursor)?;
    let flags = read_u8(bytes, cursor)?;
    let attrs = decode_attr_pairs(bytes, cursor)?;
    let text = if flags & 1 != 0 {
        Some(decode_string(bytes, cursor)?)
    } else {
        None
    };
    let child_count = read_u16_cursor(bytes, cursor)? as usize;
    let mut children = Vec::new();
    for _ in 0..child_count {
        children.push(decode_node(bytes, cursor, depth + 1)?);
    }
    Ok(IconNodeArtifact {
        tag,
        attrs,
        children,
        text,
    })
}

fn encode_attr_pairs(attrs: &[IconAttrPair], out: &mut Vec<u8>) -> Result<(), IconPackError> {
    encode_u16(checked_u16(attrs.len(), "attribute count")?, out);
    for attr in attrs {
        encode_string(&attr.name, out)?;
        encode_string(&attr.value, out)?;
    }
    Ok(())
}

fn decode_attr_pairs(
    bytes: &[u8],
    cursor: &mut usize,
) -> Result<SmallVec<[IconAttrPair; 4]>, IconPackError> {
    let count = read_u16_cursor(bytes, cursor)? as usize;
    let mut attrs = SmallVec::<[IconAttrPair; 4]>::new();
    for _ in 0..count {
        attrs.push(IconAttrPair {
            name: decode_string(bytes, cursor)?,
            value: decode_string(bytes, cursor)?,
        });
    }
    Ok(attrs)
}

fn encode_string(value: &str, out: &mut Vec<u8>) -> Result<(), IconPackError> {
    let bytes = value.as_bytes();
    let len = u16::try_from(bytes.len())
        .map_err(|_| IconPackError::InvalidGlyph("string too long".to_string()))?;
    encode_u16(len, out);
    out.extend_from_slice(bytes);
    Ok(())
}

fn decode_string(bytes: &[u8], cursor: &mut usize) -> Result<String, IconPackError> {
    let len = read_u16_cursor(bytes, cursor)? as usize;
    let end = cursor
        .checked_add(len)
        .ok_or_else(|| IconPackError::InvalidGlyph("string overflow".to_string()))?;
    let slice = bytes.get(*cursor..end).ok_or(IconPackError::Truncated)?;
    *cursor = end;
    String::from_utf8(slice.to_vec())
        .map_err(|error| IconPackError::InvalidGlyph(error.to_string()))
}

fn encode_u16(value: u16, out: &mut Vec<u8>) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn encode_f32(value: f32, out: &mut Vec<u8>) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn checked_u8(value: usize, field: &'static str) -> Result<u8, IconPackError> {
    u8::try_from(value).map_err(|_| IconPackError::InvalidManifest(field))
}

fn checked_u16(value: usize, field: &'static str) -> Result<u16, IconPackError> {
    u16::try_from(value).map_err(|_| IconPackError::InvalidManifest(field))
}

fn checked_u32(value: usize, field: &'static str) -> Result<u32, IconPackError> {
    u32::try_from(value).map_err(|_| IconPackError::InvalidManifest(field))
}

fn read_u8(bytes: &[u8], cursor: &mut usize) -> Result<u8, IconPackError> {
    let value = *bytes.get(*cursor).ok_or(IconPackError::Truncated)?;
    *cursor += 1;
    Ok(value)
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, IconPackError> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or(IconPackError::Truncated)?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u16_cursor(bytes: &[u8], cursor: &mut usize) -> Result<u16, IconPackError> {
    let value = read_u16(bytes, *cursor)?;
    *cursor += 2;
    Ok(value)
}

fn read_f32(bytes: &[u8], cursor: &mut usize) -> Result<f32, IconPackError> {
    let slice = bytes
        .get(*cursor..*cursor + 4)
        .ok_or(IconPackError::Truncated)?;
    *cursor += 4;
    Ok(f32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}
