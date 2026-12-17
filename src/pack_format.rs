pub(crate) const MAX_PACK_BLOCK_BYTES: usize = 16 * 1024 * 1024;

// A manifest can span multiple blocks. Each token must fit in a single block.
// Count JSON escapes at their encoded length and keep rs-json's depth bound.
pub(crate) fn manifest_limits() -> rs_json::Limits {
    rs_json::Limits {
        max_document_bytes: 64 * 1024 * 1024,
        max_token_bytes: MAX_PACK_BLOCK_BYTES,
        ..rs_json::Limits::default()
    }
}

#[cfg(feature = "icon-pack")]
pub(crate) fn check_icon_node_depth(depth: usize) -> Result<(), &'static str> {
    if depth >= 64 {
        return Err("icon tree exceeds 64 levels");
    }
    Ok(())
}

// Block starts occupy 32 bits on disk. The end of the final block can be larger.
pub(crate) fn next_block_offset(end: &mut u64, length: u32) -> Result<u32, &'static str> {
    let start = u32::try_from(*end).map_err(|_| "compressed block offset exceeds u32")?;
    *end += u64::from(length);
    Ok(start)
}

// A small window bounds in-flight scratch space. Only the caller assigns
// payload offsets, in input order, even if workers finish out of order.
pub(crate) fn for_each_block<T: Sync, B: Send, E: Send>(
    items: &[T],
    size: usize,
    encode: impl Fn(usize, &[T]) -> Result<B, E> + Sync,
    mut append: impl FnMut(B),
) -> Result<(), E> {
    #[cfg(feature = "parallel")]
    if items.len() > size {
        use rayon::prelude::*;
        // Pack block sizes have already been checked to fit u8.
        const WINDOW: usize = 8;
        for (window, items) in items.chunks(size * WINDOW).enumerate() {
            let blocks: Vec<_> = items
                .par_chunks(size)
                .enumerate()
                .map(|(i, chunk)| encode(window * WINDOW + i, chunk))
                .collect();
            for block in blocks {
                append(block?);
            }
        }
        return Ok(());
    }
    for (i, chunk) in items.chunks(size).enumerate() {
        append(encode(i, chunk)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::next_block_offset;

    #[test]
    fn manifest_can_span_blocks_but_retains_finite_token_and_document_budgets() {
        let limits = super::manifest_limits();
        assert_eq!(limits.max_token_bytes, 16 * 1024 * 1024);
        assert_eq!(limits.max_document_bytes, 64 * 1024 * 1024);
        assert_eq!(limits.max_depth, rs_json::Limits::default().max_depth);
    }

    #[test]
    fn block_starts_must_fit_the_pack_index() {
        let mut end = 0;
        assert_eq!(next_block_offset(&mut end, u32::MAX), Ok(0));
        assert_eq!(next_block_offset(&mut end, 1), Ok(u32::MAX));
        assert_eq!(end, u64::from(u32::MAX) + 1);
        assert!(next_block_offset(&mut end, 1).is_err());
    }
}
