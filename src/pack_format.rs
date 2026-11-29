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

#[cfg(test)]
mod tests {
    use super::next_block_offset;

    #[test]
    fn block_starts_must_fit_the_pack_index() {
        let mut end = 0;
        assert_eq!(next_block_offset(&mut end, u32::MAX), Ok(0));
        assert_eq!(next_block_offset(&mut end, 1), Ok(u32::MAX));
        assert_eq!(end, u64::from(u32::MAX) + 1);
        assert!(next_block_offset(&mut end, 1).is_err());
    }
}
