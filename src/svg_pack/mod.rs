#[cfg(not(target_arch = "wasm32"))]
use bytemuck::{Pod, Zeroable};
use std::{cmp::Ordering, collections::BTreeSet, mem::size_of, num::NonZeroUsize, sync::Arc};

use lru::LruCache;
use lz4_flex::block::{compress, decompress_into};
use rapidhash::v3::{DEFAULT_RAPID_SECRETS, RapidSecrets, rapidhash_v3_seeded};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use smallvec::SmallVec;
use thiserror::Error;
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout,
    byteorder::little_endian::{U16, U32, U64},
};

use crate::pack_format::next_block_offset;

const SVG_PACK_MAGIC: [u8; 4] = *b"SVPK";
const SVG_PACK_VERSION: u16 = 1;
const SVG_PACK_CODEC_LZ4: u8 = 1;
const SVG_PACK_PRIMARY_SECRETS: RapidSecrets = DEFAULT_RAPID_SECRETS;
const SVG_PACK_GUARD_SECRETS: RapidSecrets = RapidSecrets::seed(0x51f2_9d3a_b7c4_6219);

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawSvgPackHeader {
    magic: [u8; 4],
    version: U16,
    flags: U16,
    asset_count: U32,
    block_count: U32,
    lookup_offset: U64,
    block_index_offset: U64,
    payload_offset: U64,
}

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawSvgPackLookupEntry {
    key_hash: U64,
    asset_id: U32,
    block_id: U32,
    slot_in_block: u8,
    flags: U16,
    reserved: [u8; 5],
    key_guard: U32,
}

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawSvgPackBlockEntry {
    first_asset_id: U32,
    asset_count: u8,
    codec: u8,
    flags: U16,
    compressed_offset: U32,
    compressed_len: U32,
    raw_len: U32,
}

#[derive(Clone, Copy, Debug, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C)]
struct RawDecodedSvgMeta {
    asset_id: U32,
    payload_offset: U32,
    payload_len: U32,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, FromBytes, Immutable, KnownLayout, Pod, Zeroable)]
#[repr(C)]
struct MmapSvgPackHeader {
    magic: [u8; 4],
    version: [u8; 2],
    flags: [u8; 2],
    asset_count: [u8; 4],
    block_count: [u8; 4],
    lookup_offset: [u8; 8],
    block_index_offset: [u8; 8],
    payload_offset: [u8; 8],
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, FromBytes, Immutable, KnownLayout, Pod, Zeroable)]
#[repr(C)]
struct MmapSvgPackLookupEntry {
    key_hash: [u8; 8],
    asset_id: [u8; 4],
    block_id: [u8; 4],
    slot_in_block: u8,
    flags: [u8; 2],
    reserved: [u8; 5],
    key_guard: [u8; 4],
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, FromBytes, Immutable, KnownLayout, Pod, Zeroable)]
#[repr(C)]
struct MmapSvgPackBlockEntry {
    first_asset_id: [u8; 4],
    asset_count: u8,
    codec: u8,
    flags: [u8; 2],
    compressed_offset: [u8; 4],
    compressed_len: [u8; 4],
    raw_len: [u8; 4],
}

#[derive(Debug, Error)]
pub enum SvgPackError {
    #[error("uncompressed pack blocks may contain at most 16 MiB")]
    BlockTooLarge,
    #[error("svg pack io failed: {0}")]
    Io(#[from] std::io::Error),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("svg pack file mapping failed: {0}")]
    Mmap(#[from] rs_mmap::MmapError),
    #[error("svg pack manifest json is invalid: {0}")]
    ManifestJson(String),
    #[error("svg pack manifest schema `{0}` is unsupported")]
    UnsupportedManifestSchema(String),
    #[error("svg pack magic is invalid")]
    InvalidMagic,
    #[error("svg pack version {0} is unsupported")]
    UnsupportedPackVersion(u16),
    #[error("svg pack bytes are truncated")]
    Truncated,
    #[error("svg pack offset is out of range")]
    OutOfRange,
    #[error("svg pack codec {0} is unsupported")]
    UnsupportedCodec(u8),
    #[error("svg asset `{0}` is missing")]
    MissingAsset(String),
    #[error("svg pack block decode failed: {0}")]
    BlockDecode(String),
    #[error("svg pack block decompression failed: {0}")]
    BlockDecompress(String),
    #[error("svg asset payload is invalid: {0}")]
    InvalidAsset(String),
    #[error("svg manifest field is invalid: {0}")]
    InvalidManifest(&'static str),
    #[error("svg asset `{key}` sha256 mismatch: expected {expected}, got {actual}")]
    Sha256Mismatch {
        key: String,
        expected: String,
        actual: String,
    },
    #[error("svg asset `{0}` leaks Quranpedia namespace metadata")]
    NamespaceLeak(String),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SvgPackManifest {
    pub schema: String,
    pub pack_id: String,
    pub stats: SvgPackManifestStats,
    pub assets: Vec<SvgPackManifestAsset>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SvgPackManifestStats {
    pub asset_count: usize,
    #[serde(default)]
    pub page_count: usize,
    #[serde(default)]
    pub ayah_count: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SvgPackManifestAsset {
    pub key: String,
    #[serde(default)]
    pub kind: Option<String>,
    pub content: String,
    pub sha256: String,
    pub bytes: usize,
    #[serde(default)]
    pub view_box: Option<String>,
    #[serde(default)]
    pub page: Option<u16>,
    #[serde(default)]
    pub surahs: Vec<u8>,
    #[serde(default)]
    pub ayahs: Vec<SvgPackAyahRef>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SvgPackAyahRef {
    pub global_ayah: u16,
    pub surah: u8,
    pub ayah: u16,
    pub key: String,
    #[serde(default)]
    pub polygon_count: u16,
    #[serde(default)]
    pub svg_element_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PackedSvgAsset {
    pub key: String,
    pub kind: Option<String>,
    pub content: String,
    pub sha256: String,
    pub bytes: usize,
    pub view_box: Option<String>,
    pub page: Option<u16>,
    pub surahs: Vec<u8>,
    pub ayahs: Vec<SvgPackAyahRef>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgPackHeader {
    pub version: u16,
    pub flags: u16,
    pub asset_count: u32,
    pub block_count: u32,
    pub lookup_offset: u64,
    pub block_index_offset: u64,
    pub payload_offset: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgPackLookupEntry {
    pub key_hash: u64,
    pub key_guard: u32,
    pub asset_id: u32,
    pub block_id: u32,
    pub slot_in_block: u8,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgPackBlockEntry {
    pub first_asset_id: u32,
    pub asset_count: u8,
    pub codec: u8,
    pub flags: u16,
    pub compressed_offset: u32,
    pub compressed_len: u32,
    pub raw_len: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SvgPackArtifact {
    pub bytes: Vec<u8>,
    pub header: SvgPackHeader,
    pub lookup_len: usize,
    pub block_len: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SvgPackBuildCfg {
    pub block_size: usize,
}

impl SvgPackBuildCfg {
    #[must_use]
    pub const fn new() -> Self {
        Self { block_size: 4 }
    }

    #[must_use]
    pub const fn with_block_size(mut self, block_size: usize) -> Self {
        self.block_size = block_size;
        self
    }
}

impl Default for SvgPackBuildCfg {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SvgPackRuntimeCfg {
    pub block_cache_capacity: usize,
}

impl SvgPackRuntimeCfg {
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

impl From<RawSvgPackHeader> for SvgPackHeader {
    fn from(value: RawSvgPackHeader) -> Self {
        Self {
            version: value.version.get(),
            flags: value.flags.get(),
            asset_count: value.asset_count.get(),
            block_count: value.block_count.get(),
            lookup_offset: value.lookup_offset.get(),
            block_index_offset: value.block_index_offset.get(),
            payload_offset: value.payload_offset.get(),
        }
    }
}

impl SvgPackHeader {
    fn to_raw(self) -> RawSvgPackHeader {
        RawSvgPackHeader {
            magic: SVG_PACK_MAGIC,
            version: U16::new(self.version),
            flags: U16::new(self.flags),
            asset_count: U32::new(self.asset_count),
            block_count: U32::new(self.block_count),
            lookup_offset: U64::new(self.lookup_offset),
            block_index_offset: U64::new(self.block_index_offset),
            payload_offset: U64::new(self.payload_offset),
        }
    }
}

impl From<RawSvgPackLookupEntry> for SvgPackLookupEntry {
    fn from(value: RawSvgPackLookupEntry) -> Self {
        Self {
            key_hash: value.key_hash.get(),
            asset_id: value.asset_id.get(),
            block_id: value.block_id.get(),
            slot_in_block: value.slot_in_block,
            flags: value.flags.get(),
            key_guard: value.key_guard.get(),
        }
    }
}

impl SvgPackLookupEntry {
    fn to_raw(self) -> RawSvgPackLookupEntry {
        RawSvgPackLookupEntry {
            key_hash: U64::new(self.key_hash),
            asset_id: U32::new(self.asset_id),
            block_id: U32::new(self.block_id),
            slot_in_block: self.slot_in_block,
            flags: U16::new(self.flags),
            reserved: [0; 5],
            key_guard: U32::new(self.key_guard),
        }
    }
}

impl From<RawSvgPackBlockEntry> for SvgPackBlockEntry {
    fn from(value: RawSvgPackBlockEntry) -> Self {
        Self {
            first_asset_id: value.first_asset_id.get(),
            asset_count: value.asset_count,
            codec: value.codec,
            flags: value.flags.get(),
            compressed_offset: value.compressed_offset.get(),
            compressed_len: value.compressed_len.get(),
            raw_len: value.raw_len.get(),
        }
    }
}

impl SvgPackBlockEntry {
    fn to_raw(self) -> RawSvgPackBlockEntry {
        RawSvgPackBlockEntry {
            first_asset_id: U32::new(self.first_asset_id),
            asset_count: self.asset_count,
            codec: self.codec,
            flags: U16::new(self.flags),
            compressed_offset: U32::new(self.compressed_offset),
            compressed_len: U32::new(self.compressed_len),
            raw_len: U32::new(self.raw_len),
        }
    }
}

#[derive(Clone, Debug)]
enum SvgPackBytes {
    Shared(Arc<[u8]>),
    #[cfg(not(target_arch = "wasm32"))]
    Mapped(rs_mmap::ReadOnlyMmap),
}

impl SvgPackBytes {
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
    metas: SmallVec<[DecodedSvgMeta; 8]>,
    payload_offset: usize,
}

impl CachedBlock {
    fn asset_bytes(&self, slot_in_block: usize) -> Result<&[u8], SvgPackError> {
        let meta = self
            .metas
            .get(slot_in_block)
            .ok_or_else(|| SvgPackError::BlockDecode("slot out of range".to_string()))?;
        let start = self
            .payload_offset
            .checked_add(meta.payload_offset as usize)
            .ok_or(SvgPackError::OutOfRange)?;
        let end = start
            .checked_add(meta.payload_len as usize)
            .ok_or(SvgPackError::OutOfRange)?;
        self.bytes.get(start..end).ok_or(SvgPackError::OutOfRange)
    }
}

#[derive(Debug)]
pub struct SvgPackRuntime {
    bytes: SvgPackBytes,
    header: SvgPackHeader,
    lookup: Vec<SvgPackLookupEntry>,
    blocks: Vec<SvgPackBlockEntry>,
    scratch: Vec<u8>,
    block_cache: Option<LruCache<u32, CachedBlock>>,
}

impl SvgPackRuntime {
    pub fn from_bytes(bytes: Arc<[u8]>) -> Result<Self, SvgPackError> {
        Self::from_bytes_with_cfg(bytes, SvgPackRuntimeCfg::default())
    }

    pub fn from_bytes_with_cfg(
        bytes: Arc<[u8]>,
        cfg: SvgPackRuntimeCfg,
    ) -> Result<Self, SvgPackError> {
        Self::from_backing(SvgPackBytes::Shared(bytes), cfg)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap_file(path: impl AsRef<std::path::Path>) -> Result<Self, SvgPackError> {
        Self::from_mmap_file_with_cfg(path, SvgPackRuntimeCfg::default())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap(mmap: rs_mmap::ReadOnlyMmap) -> Result<Self, SvgPackError> {
        Self::from_mmap_with_cfg(mmap, SvgPackRuntimeCfg::default())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap_file_with_cfg(
        path: impl AsRef<std::path::Path>,
        cfg: SvgPackRuntimeCfg,
    ) -> Result<Self, SvgPackError> {
        let mmap = rs_mmap::ReadOnlyMmap::open(path)?;
        Self::from_mmap_with_cfg(mmap, cfg)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_mmap_with_cfg(
        mmap: rs_mmap::ReadOnlyMmap,
        cfg: SvgPackRuntimeCfg,
    ) -> Result<Self, SvgPackError> {
        Self::from_backing(SvgPackBytes::Mapped(mmap), cfg)
    }

    fn from_backing(bytes: SvgPackBytes, cfg: SvgPackRuntimeCfg) -> Result<Self, SvgPackError> {
        let (header, lookup, blocks) = match &bytes {
            SvgPackBytes::Shared(shared) => {
                let bytes_slice = shared.as_ref();
                let header = decode_header(bytes_slice)?;
                let lookup = decode_lookup_entries(
                    bytes_slice,
                    usize::try_from(header.lookup_offset).map_err(|_| SvgPackError::OutOfRange)?,
                    header.asset_count as usize,
                )?;
                let blocks = decode_block_entries(
                    bytes_slice,
                    usize::try_from(header.block_index_offset)
                        .map_err(|_| SvgPackError::OutOfRange)?,
                    header.block_count as usize,
                )?;
                (header, lookup, blocks)
            }
            #[cfg(not(target_arch = "wasm32"))]
            SvgPackBytes::Mapped(mapped) => {
                let header = decode_mapped_header(mapped)?;
                let lookup = decode_mapped_lookup_entries(
                    mapped,
                    usize::try_from(header.lookup_offset).map_err(|_| SvgPackError::OutOfRange)?,
                    header.asset_count as usize,
                )?;
                let blocks = decode_mapped_block_entries(
                    mapped,
                    usize::try_from(header.block_index_offset)
                        .map_err(|_| SvgPackError::OutOfRange)?,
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
                    .ok_or(SvgPackError::InvalidManifest("block_cache_capacity"))?,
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
    pub const fn header(&self) -> SvgPackHeader {
        self.header
    }

    #[must_use]
    pub fn cached_block_count(&self) -> usize {
        self.block_cache.as_ref().map_or(0, LruCache::len)
    }

    pub fn resolve_asset(&mut self, key: &str) -> Result<PackedSvgAsset, SvgPackError> {
        let key_hash = hash_svg_key(key);
        let key_guard = hash_svg_key_guard(key);
        let index = self
            .lookup
            .binary_search_by(|entry| compare_lookup_key(entry, key_hash))
            .map_err(|_| SvgPackError::MissingAsset(key.to_string()))?;
        let (start, end) = self.lookup_bucket_bounds(index, key_hash);
        for prefer_guard in [true, false] {
            for bucket_index in start..end {
                let lookup = self.lookup[bucket_index];
                if prefer_guard && lookup.key_guard != key_guard {
                    continue;
                }
                if !prefer_guard && lookup.key_guard == key_guard {
                    continue;
                }
                let block = self
                    .blocks
                    .get(lookup.block_id as usize)
                    .copied()
                    .ok_or(SvgPackError::OutOfRange)?;
                let asset_bytes = if self.block_cache.is_some() {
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
                    let cache = self.block_cache.as_mut().ok_or(SvgPackError::OutOfRange)?;
                    let cached = cache.get(&block_id).ok_or(SvgPackError::OutOfRange)?;
                    cached.asset_bytes(lookup.slot_in_block as usize)?
                } else {
                    self.decode_asset_payload(&block, lookup.slot_in_block as usize)?
                };
                let asset = decode_packed_svg_asset(asset_bytes)?;
                if asset.key == key {
                    return Ok(asset);
                }
            }
        }
        Err(SvgPackError::MissingAsset(key.to_string()))
    }

    fn lookup_bucket_bounds(&self, index: usize, key_hash: u64) -> (usize, usize) {
        let mut start = index;
        while start > 0 && compare_lookup_key(&self.lookup[start - 1], key_hash).is_eq() {
            start -= 1;
        }
        let mut end = index + 1;
        while end < self.lookup.len() && compare_lookup_key(&self.lookup[end], key_hash).is_eq() {
            end += 1;
        }
        (start, end)
    }

    fn decode_cached_block(
        &mut self,
        block: &SvgPackBlockEntry,
    ) -> Result<CachedBlock, SvgPackError> {
        self.decode_block_into_scratch(block)?;
        let decoded = decode_block_payload(&self.scratch)?;
        Ok(CachedBlock {
            bytes: Arc::<[u8]>::from(self.scratch.as_slice()),
            metas: decoded.metas,
            payload_offset: decoded.payload_offset,
        })
    }

    fn decode_asset_payload<'a>(
        &'a mut self,
        block: &SvgPackBlockEntry,
        slot_in_block: usize,
    ) -> Result<&'a [u8], SvgPackError> {
        self.decode_block_into_scratch(block)?;
        let decoded = decode_block_payload(&self.scratch)?;
        let meta = decoded
            .metas
            .get(slot_in_block)
            .ok_or_else(|| SvgPackError::BlockDecode("slot out of range".to_string()))?;
        let start = decoded
            .payload_offset
            .checked_add(meta.payload_offset as usize)
            .ok_or(SvgPackError::OutOfRange)?;
        let end = start
            .checked_add(meta.payload_len as usize)
            .ok_or(SvgPackError::OutOfRange)?;
        self.scratch.get(start..end).ok_or(SvgPackError::OutOfRange)
    }

    fn decode_block_into_scratch(&mut self, block: &SvgPackBlockEntry) -> Result<(), SvgPackError> {
        if block.codec != SVG_PACK_CODEC_LZ4 {
            return Err(SvgPackError::UnsupportedCodec(block.codec));
        }
        let payload_start = self
            .header
            .payload_offset
            .checked_add(u64::from(block.compressed_offset))
            .and_then(|offset| usize::try_from(offset).ok())
            .ok_or(SvgPackError::OutOfRange)?;
        let payload_end = payload_start
            .checked_add(block.compressed_len as usize)
            .ok_or(SvgPackError::OutOfRange)?;
        let compressed = self
            .bytes
            .as_slice()
            .get(payload_start..payload_end)
            .ok_or(SvgPackError::OutOfRange)?;

        if block.raw_len as usize > crate::MAX_PACK_BLOCK_BYTES {
            return Err(SvgPackError::BlockTooLarge);
        }
        self.scratch.clear();
        self.scratch.resize(block.raw_len as usize, 0);
        let decoded_len = decompress_into(compressed, &mut self.scratch)
            .map_err(|error| SvgPackError::BlockDecompress(error.to_string()))?;
        if decoded_len != self.scratch.len() {
            return Err(SvgPackError::BlockDecode(
                "decoded block length mismatch".into(),
            ));
        }
        Ok(())
    }
}

pub fn build_svg_pack_from_manifest_bytes(
    manifest_bytes: &[u8],
    cfg: SvgPackBuildCfg,
) -> Result<SvgPackArtifact, SvgPackError> {
    let manifest: SvgPackManifest =
        rs_json::from_slice_with_limits(manifest_bytes, crate::pack_format::manifest_limits())
            .map_err(|error| SvgPackError::ManifestJson(error.to_string()))?;
    build_svg_pack_from_manifest(&manifest, cfg)
}

pub fn build_svg_pack_from_manifest(
    manifest: &SvgPackManifest,
    cfg: SvgPackBuildCfg,
) -> Result<SvgPackArtifact, SvgPackError> {
    validate_manifest(manifest, cfg)?;

    let mut assets = manifest
        .assets
        .iter()
        .map(PackedSvgAsset::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    assets.sort_by(|left, right| left.key.cmp(&right.key));

    let mut lookup = Vec::with_capacity(assets.len());
    let mut blocks = Vec::new();
    let mut compressed_blocks = Vec::new();
    crate::pack_format::for_each_block(
        &assets,
        cfg.block_size,
        |block_id, chunk| {
            let mut entries = Vec::with_capacity(chunk.len());
            let mut raw = Vec::new();
            encode_u16(checked_u16(chunk.len(), "svg block length")?, &mut raw);
            encode_u16(0, &mut raw);

            let meta_start = raw.len();
            raw.resize(meta_start + chunk.len() * size_of::<RawDecodedSvgMeta>(), 0);

            let mut metas = Vec::with_capacity(chunk.len());
            let payload_base = raw.len();
            for (slot, asset) in chunk.iter().enumerate() {
                let asset_id = checked_u32(block_id * cfg.block_size + slot, "asset id")?;
                let encoded = encode_packed_svg_asset(asset)?;
                let payload_offset = checked_u32(raw.len() - payload_base, "svg payload offset")?;
                let payload_len = checked_u32(encoded.len(), "svg payload length")?;
                raw.extend_from_slice(&encoded);
                metas.push((asset_id, payload_offset, payload_len));
                entries.push(SvgPackLookupEntry {
                    key_hash: hash_svg_key(&asset.key),
                    key_guard: hash_svg_key_guard(&asset.key),
                    asset_id,
                    block_id: checked_u32(block_id, "svg block id")?,
                    slot_in_block: checked_u8(metas.len() - 1, "svg slot index")?,
                    flags: 0,
                });
            }

            for (index, meta) in metas.iter().enumerate() {
                let offset = meta_start + index * size_of::<RawDecodedSvgMeta>();
                let raw_meta = RawDecodedSvgMeta {
                    asset_id: U32::new(meta.0),
                    payload_offset: U32::new(meta.1),
                    payload_len: U32::new(meta.2),
                };
                raw[offset..offset + size_of::<RawDecodedSvgMeta>()]
                    .copy_from_slice(raw_meta.as_bytes());
            }

            if raw.len() > crate::MAX_PACK_BLOCK_BYTES {
                return Err(SvgPackError::BlockTooLarge);
            }
            let compressed = compress(&raw);
            let first_asset_id = metas.first().map_or(0, |meta| meta.0);
            let block = SvgPackBlockEntry {
                first_asset_id,
                asset_count: checked_u8(chunk.len(), "svg count per block")?,
                codec: SVG_PACK_CODEC_LZ4,
                flags: 0,
                compressed_offset: 0,
                compressed_len: checked_u32(compressed.len(), "compressed svg block length")?,
                raw_len: checked_u32(raw.len(), "raw svg block length")?,
            };
            Ok::<_, SvgPackError>((entries, block, compressed))
        },
        |(entries, block, compressed)| {
            lookup.extend(entries);
            blocks.push(block);
            compressed_blocks.push(compressed);
        },
    )?;

    lookup.sort_by(|left, right| {
        left.key_hash
            .cmp(&right.key_hash)
            .then_with(|| left.asset_id.cmp(&right.asset_id))
    });

    let header_len = size_of::<RawSvgPackHeader>();
    let lookup_offset = header_len as u64;
    let lookup_bytes_len = lookup.len() * size_of::<RawSvgPackLookupEntry>();
    let block_index_offset = lookup_offset + lookup_bytes_len as u64;
    let block_bytes_len = blocks.len() * size_of::<RawSvgPackBlockEntry>();
    let payload_offset = block_index_offset + block_bytes_len as u64;

    let mut running_payload_offset = 0u64;
    for block in &mut blocks {
        block.compressed_offset =
            next_block_offset(&mut running_payload_offset, block.compressed_len)
                .map_err(|_| SvgPackError::OutOfRange)?;
    }

    let header = SvgPackHeader {
        version: SVG_PACK_VERSION,
        flags: 0,
        asset_count: checked_u32(assets.len(), "svg asset count")?,
        block_count: checked_u32(blocks.len(), "svg block count")?,
        lookup_offset,
        block_index_offset,
        payload_offset,
    };

    let capacity = usize::try_from(payload_offset + running_payload_offset)
        .map_err(|_| SvgPackError::OutOfRange)?;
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

    Ok(SvgPackArtifact {
        bytes,
        header,
        lookup_len: lookup.len(),
        block_len: blocks.len(),
    })
}

#[must_use]
pub fn svg_sha256_hex(content: impl AsRef<[u8]>) -> String {
    let digest = Sha256::digest(content.as_ref());
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

impl TryFrom<&SvgPackManifestAsset> for PackedSvgAsset {
    type Error = SvgPackError;

    fn try_from(value: &SvgPackManifestAsset) -> Result<Self, Self::Error> {
        validate_asset(value)?;
        Ok(Self {
            key: value.key.clone(),
            kind: value.kind.clone(),
            content: value.content.clone(),
            sha256: value.sha256.clone(),
            bytes: value.bytes,
            view_box: value.view_box.clone(),
            page: value.page,
            surahs: value.surahs.clone(),
            ayahs: value.ayahs.clone(),
        })
    }
}

struct DecodedBlock<'a> {
    metas: SmallVec<[DecodedSvgMeta; 8]>,
    payload_offset: usize,
    _bytes: &'a [u8],
}

#[derive(Clone, Copy, Debug)]
struct DecodedSvgMeta {
    payload_offset: u32,
    payload_len: u32,
}

fn validate_manifest(manifest: &SvgPackManifest, cfg: SvgPackBuildCfg) -> Result<(), SvgPackError> {
    if manifest.schema != "rs-svg.svg_pack.v1" && manifest.schema != "rs-quran.svg_manifest.v1" {
        return Err(SvgPackError::UnsupportedManifestSchema(
            manifest.schema.clone(),
        ));
    }
    if cfg.block_size == 0 || cfg.block_size > u8::MAX as usize {
        return Err(SvgPackError::InvalidManifest("block_size"));
    }
    if manifest.stats.asset_count != manifest.assets.len() {
        return Err(SvgPackError::InvalidManifest("asset_count"));
    }
    let page_count = manifest
        .assets
        .iter()
        .filter(|asset| asset.page.is_some())
        .count();
    if manifest.stats.page_count != 0 && manifest.stats.page_count != page_count {
        return Err(SvgPackError::InvalidManifest("page_count"));
    }
    let ayah_count = manifest
        .assets
        .iter()
        .map(|asset| asset.ayahs.len())
        .sum::<usize>();
    if manifest.stats.ayah_count != 0 && manifest.stats.ayah_count != ayah_count {
        return Err(SvgPackError::InvalidManifest("ayah_count"));
    }

    let mut keys = BTreeSet::new();
    for asset in &manifest.assets {
        if !keys.insert(asset.key.as_str()) {
            return Err(SvgPackError::InvalidManifest("duplicate key"));
        }
        if manifest.schema == "rs-quran.svg_manifest.v1" {
            validate_quran_namespaces(asset)?;
        }
    }
    Ok(())
}

fn validate_asset(asset: &SvgPackManifestAsset) -> Result<(), SvgPackError> {
    if asset.key.trim().is_empty() {
        return Err(SvgPackError::InvalidManifest("key"));
    }
    if asset.content.trim().is_empty() {
        return Err(SvgPackError::InvalidManifest("content"));
    }
    if asset.bytes != asset.content.len() {
        return Err(SvgPackError::InvalidManifest("bytes"));
    }
    let actual = svg_sha256_hex(asset.content.as_bytes());
    if actual != asset.sha256 {
        return Err(SvgPackError::Sha256Mismatch {
            key: asset.key.clone(),
            expected: asset.sha256.clone(),
            actual,
        });
    }
    Ok(())
}

fn validate_quran_namespaces(asset: &SvgPackManifestAsset) -> Result<(), SvgPackError> {
    let document = roxmltree::Document::parse(&asset.content)
        .map_err(|error| SvgPackError::InvalidAsset(format!("{}: {error}", asset.key)))?;
    for node in document.descendants().filter(roxmltree::Node::is_element) {
        if node.namespaces().any(|ns| {
            ns.name() == Some("ayah")
                || ns
                    .uri()
                    .strip_prefix("https://quranpedia.net")
                    .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with(['/', '?', '#']))
        }) {
            return Err(SvgPackError::NamespaceLeak(asset.key.clone()));
        }
    }
    Ok(())
}

fn encode_packed_svg_asset(asset: &PackedSvgAsset) -> Result<Vec<u8>, SvgPackError> {
    rs_json::to_vec(asset).map_err(|error| SvgPackError::InvalidAsset(error.to_string()))
}

fn decode_packed_svg_asset(bytes: &[u8]) -> Result<PackedSvgAsset, SvgPackError> {
    rs_json::from_slice_with_limits(
        bytes,
        rs_json::Limits {
            max_document_bytes: crate::MAX_PACK_BLOCK_BYTES as u64,
            max_token_bytes: crate::MAX_PACK_BLOCK_BYTES,
            ..rs_json::Limits::default()
        },
    )
    .map_err(|error| SvgPackError::InvalidAsset(error.to_string()))
}

fn hash_svg_key(key: &str) -> u64 {
    rapidhash_v3_seeded(key.as_bytes(), &SVG_PACK_PRIMARY_SECRETS)
}

fn hash_svg_key_guard(key: &str) -> u32 {
    let hash = rapidhash_v3_seeded(key.as_bytes(), &SVG_PACK_GUARD_SECRETS);
    let bytes = hash.to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn compare_lookup_key(entry: &SvgPackLookupEntry, key_hash: u64) -> Ordering {
    entry.key_hash.cmp(&key_hash)
}

fn encode_header(header: &SvgPackHeader, out: &mut Vec<u8>) {
    out.extend_from_slice(header.to_raw().as_bytes());
}

fn decode_header(bytes: &[u8]) -> Result<SvgPackHeader, SvgPackError> {
    if bytes.len() < size_of::<RawSvgPackHeader>() {
        return Err(SvgPackError::Truncated);
    }
    let raw = RawSvgPackHeader::ref_from_bytes(&bytes[..size_of::<RawSvgPackHeader>()])
        .map_err(|_| SvgPackError::Truncated)?;
    if raw.magic != SVG_PACK_MAGIC {
        return Err(SvgPackError::InvalidMagic);
    }
    let version = raw.version.get();
    if version != SVG_PACK_VERSION {
        return Err(SvgPackError::UnsupportedPackVersion(version));
    }
    Ok((*raw).into())
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_mapped_header(mmap: &rs_mmap::ReadOnlyMmap) -> Result<SvgPackHeader, SvgPackError> {
    let header_slice = mmap.slice(0..size_of::<MmapSvgPackHeader>())?;
    let raw = header_slice.view::<MmapSvgPackHeader>()?;
    if raw.magic != SVG_PACK_MAGIC {
        return Err(SvgPackError::InvalidMagic);
    }
    let version = u16::from_le_bytes(raw.version);
    if version != SVG_PACK_VERSION {
        return Err(SvgPackError::UnsupportedPackVersion(version));
    }
    Ok(SvgPackHeader {
        version,
        flags: u16::from_le_bytes(raw.flags),
        asset_count: u32::from_le_bytes(raw.asset_count),
        block_count: u32::from_le_bytes(raw.block_count),
        lookup_offset: u64::from_le_bytes(raw.lookup_offset),
        block_index_offset: u64::from_le_bytes(raw.block_index_offset),
        payload_offset: u64::from_le_bytes(raw.payload_offset),
    })
}

fn encode_lookup_entry(entry: &SvgPackLookupEntry, out: &mut Vec<u8>) {
    out.extend_from_slice(entry.to_raw().as_bytes());
}

fn decode_lookup_entries(
    bytes: &[u8],
    start: usize,
    count: usize,
) -> Result<Vec<SvgPackLookupEntry>, SvgPackError> {
    let entry_len = size_of::<RawSvgPackLookupEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(SvgPackError::OutOfRange)?,
        )
        .ok_or(SvgPackError::OutOfRange)?;
    let slice = bytes.get(start..end).ok_or(SvgPackError::OutOfRange)?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let offset = index * entry_len;
        let raw = RawSvgPackLookupEntry::ref_from_bytes(&slice[offset..offset + entry_len])
            .map_err(|_| SvgPackError::Truncated)?;
        out.push((*raw).into());
    }
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_mapped_lookup_entries(
    mmap: &rs_mmap::ReadOnlyMmap,
    start: usize,
    count: usize,
) -> Result<Vec<SvgPackLookupEntry>, SvgPackError> {
    let entry_len = size_of::<MmapSvgPackLookupEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(SvgPackError::OutOfRange)?,
        )
        .ok_or(SvgPackError::OutOfRange)?;
    let entries_slice = mmap.slice(start..end)?;
    let raw_entries = entries_slice.view_slice::<MmapSvgPackLookupEntry>()?;
    Ok(raw_entries
        .iter()
        .map(|raw| SvgPackLookupEntry {
            key_hash: u64::from_le_bytes(raw.key_hash),
            asset_id: u32::from_le_bytes(raw.asset_id),
            block_id: u32::from_le_bytes(raw.block_id),
            slot_in_block: raw.slot_in_block,
            flags: u16::from_le_bytes(raw.flags),
            key_guard: u32::from_le_bytes(raw.key_guard),
        })
        .collect())
}

fn encode_block_entry(entry: &SvgPackBlockEntry, out: &mut Vec<u8>) {
    out.extend_from_slice(entry.to_raw().as_bytes());
}

fn decode_block_entries(
    bytes: &[u8],
    start: usize,
    count: usize,
) -> Result<Vec<SvgPackBlockEntry>, SvgPackError> {
    let entry_len = size_of::<RawSvgPackBlockEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(SvgPackError::OutOfRange)?,
        )
        .ok_or(SvgPackError::OutOfRange)?;
    let slice = bytes.get(start..end).ok_or(SvgPackError::OutOfRange)?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let offset = index * entry_len;
        let raw = RawSvgPackBlockEntry::ref_from_bytes(&slice[offset..offset + entry_len])
            .map_err(|_| SvgPackError::Truncated)?;
        out.push((*raw).into());
    }
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_mapped_block_entries(
    mmap: &rs_mmap::ReadOnlyMmap,
    start: usize,
    count: usize,
) -> Result<Vec<SvgPackBlockEntry>, SvgPackError> {
    let entry_len = size_of::<MmapSvgPackBlockEntry>();
    let end = start
        .checked_add(
            count
                .checked_mul(entry_len)
                .ok_or(SvgPackError::OutOfRange)?,
        )
        .ok_or(SvgPackError::OutOfRange)?;
    let entries_slice = mmap.slice(start..end)?;
    let raw_entries = entries_slice.view_slice::<MmapSvgPackBlockEntry>()?;
    Ok(raw_entries
        .iter()
        .map(|raw| SvgPackBlockEntry {
            first_asset_id: u32::from_le_bytes(raw.first_asset_id),
            asset_count: raw.asset_count,
            codec: raw.codec,
            flags: u16::from_le_bytes(raw.flags),
            compressed_offset: u32::from_le_bytes(raw.compressed_offset),
            compressed_len: u32::from_le_bytes(raw.compressed_len),
            raw_len: u32::from_le_bytes(raw.raw_len),
        })
        .collect())
}

fn decode_block_payload(bytes: &[u8]) -> Result<DecodedBlock<'_>, SvgPackError> {
    if bytes.len() < 4 {
        return Err(SvgPackError::BlockDecode("header truncated".to_string()));
    }
    let asset_count = read_u16(bytes, 0)? as usize;
    let meta_start = 4usize;
    let meta_len = asset_count
        .checked_mul(size_of::<RawDecodedSvgMeta>())
        .ok_or_else(|| SvgPackError::BlockDecode("meta length overflow".to_string()))?;
    let payload_start = meta_start
        .checked_add(meta_len)
        .ok_or_else(|| SvgPackError::BlockDecode("payload start overflow".to_string()))?;
    if bytes.len() < payload_start {
        return Err(SvgPackError::BlockDecode("payload truncated".to_string()));
    }
    let mut metas = SmallVec::<[DecodedSvgMeta; 8]>::new();
    for index in 0..asset_count {
        let offset = meta_start + index * size_of::<RawDecodedSvgMeta>();
        let raw = RawDecodedSvgMeta::ref_from_bytes(
            &bytes[offset..offset + size_of::<RawDecodedSvgMeta>()],
        )
        .map_err(|_| SvgPackError::BlockDecode("meta truncated".to_string()))?;
        metas.push(DecodedSvgMeta {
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

fn checked_u8(value: usize, field: &'static str) -> Result<u8, SvgPackError> {
    u8::try_from(value).map_err(|_| SvgPackError::InvalidManifest(field))
}

fn checked_u16(value: usize, field: &'static str) -> Result<u16, SvgPackError> {
    u16::try_from(value).map_err(|_| SvgPackError::InvalidManifest(field))
}

fn checked_u32(value: usize, field: &'static str) -> Result<u32, SvgPackError> {
    u32::try_from(value).map_err(|_| SvgPackError::InvalidManifest(field))
}

fn encode_u16(value: u16, out: &mut Vec<u8>) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, SvgPackError> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or(SvgPackError::Truncated)?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{
        SvgPackAyahRef, SvgPackBuildCfg, SvgPackManifest, SvgPackManifestAsset,
        SvgPackManifestStats, SvgPackRuntime, build_svg_pack_from_manifest, svg_sha256_hex,
    };

    fn fixture_manifest() -> SvgPackManifest {
        let content = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path id="verse-1" d="M0 0H10V10Z"/></svg>"#;
        SvgPackManifest {
            schema: "rs-quran.svg_manifest.v1".to_string(),
            pack_id: "quran-hafs-pages.svgpack.v1".to_string(),
            stats: SvgPackManifestStats {
                asset_count: 1,
                page_count: 1,
                ayah_count: 1,
            },
            assets: vec![SvgPackManifestAsset {
                key: "quranpedia:hafs:page:001".to_string(),
                kind: Some("quran_page".to_string()),
                content: content.to_string(),
                sha256: svg_sha256_hex(content),
                bytes: content.len(),
                view_box: Some("0 0 10 10".to_string()),
                page: Some(1),
                surahs: vec![1],
                ayahs: vec![SvgPackAyahRef {
                    global_ayah: 1,
                    surah: 1,
                    ayah: 1,
                    key: "1:1".to_string(),
                    polygon_count: 1,
                    svg_element_id: Some("verse-1".to_string()),
                }],
            }],
        }
    }

    #[test]
    fn oversized_blocks_are_rejected_before_allocation() -> Result<(), super::SvgPackError> {
        let mut pack =
            build_svg_pack_from_manifest(&fixture_manifest(), SvgPackBuildCfg::default())?;
        let field = pack.header.block_index_offset as usize
            + std::mem::offset_of!(super::RawSvgPackBlockEntry, raw_len);
        pack.bytes[field..field + 4].copy_from_slice(&(16_777_217_u32).to_le_bytes());
        let mut runtime = SvgPackRuntime::from_bytes(pack.bytes.into())?;
        assert!(matches!(
            runtime.resolve_asset("quranpedia:hafs:page:001"),
            Err(super::SvgPackError::BlockTooLarge)
        ));
        Ok(())
    }

    #[test]
    fn svg_pack_roundtrip_resolves_quran_page_metadata() {
        let artifact =
            match build_svg_pack_from_manifest(&fixture_manifest(), SvgPackBuildCfg::default()) {
                Ok(artifact) => artifact,
                Err(error) => panic!("pack should build: {error}"),
            };
        let mut runtime = match SvgPackRuntime::from_bytes(Arc::<[u8]>::from(artifact.bytes)) {
            Ok(runtime) => runtime,
            Err(error) => panic!("runtime should build: {error}"),
        };
        let page = match runtime.resolve_asset("quranpedia:hafs:page:001") {
            Ok(page) => page,
            Err(error) => panic!("page should resolve: {error}"),
        };

        assert_eq!(page.page, Some(1));
        assert_eq!(page.surahs, vec![1]);
        assert_eq!(page.ayahs.len(), 1);
        assert_eq!(page.ayahs[0].key, "1:1");
        assert!(page.content.contains("verse-1"));
    }

    fn manifest_with_content(schema: &str, content: &str) -> SvgPackManifest {
        let mut manifest = fixture_manifest();
        schema.clone_into(&mut manifest.schema);
        content.clone_into(&mut manifest.assets[0].content);
        manifest.assets[0].bytes = content.len();
        manifest.assets[0].sha256 = svg_sha256_hex(content);
        manifest
    }

    #[test]
    fn both_schemas_preserve_literal_text_and_ordinary_url_attributes()
    -> Result<(), super::SvgPackError> {
        let content = r#"<svg><title>https://quranpedia.net xmlns:ayah ayah:x=</title><!-- xmlns:ayah --><a href="https://quranpedia.net"/><g xmlns:q="https://quranpedia.net.example"/></svg>"#;
        for schema in ["rs-quran.svg_manifest.v1", "rs-svg.svg_pack.v1"] {
            let manifest = manifest_with_content(schema, content);
            let pack = build_svg_pack_from_manifest(&manifest, SvgPackBuildCfg::default())?;
            let mut runtime = SvgPackRuntime::from_bytes(pack.bytes.into())?;
            assert_eq!(
                runtime.resolve_asset(&manifest.assets[0].key)?.content,
                content
            );
        }
        Ok(())
    }

    #[test]
    fn only_the_quran_schema_forbids_quranpedia_namespaces() -> Result<(), super::SvgPackError> {
        for content in [
            r#"<svg><g xmlns:alias="https://quranpedia.net/ns"><alias:label/></g></svg>"#,
            r#"<svg xmlns="https://quranpedia.net"/>"#,
            r#"<svg><g xmlns:ayah="urn:legacy" ayah:x="5"/></svg>"#,
        ] {
            let manifest = manifest_with_content("rs-quran.svg_manifest.v1", content);
            assert!(matches!(
                build_svg_pack_from_manifest(&manifest, SvgPackBuildCfg::default()),
                Err(super::SvgPackError::NamespaceLeak(key)) if key == manifest.assets[0].key
            ));
            let generic = manifest_with_content("rs-svg.svg_pack.v1", content);
            let pack = build_svg_pack_from_manifest(&generic, SvgPackBuildCfg::default())?;
            let mut runtime = SvgPackRuntime::from_bytes(pack.bytes.into())?;
            assert_eq!(
                runtime.resolve_asset(&generic.assets[0].key)?.content,
                content
            );
        }
        Ok(())
    }
}
