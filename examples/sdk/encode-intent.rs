use fjell_semantic_toolkit::generated::{UpdateStagingAdvancedArgs, emit_update_staging_advanced};

/// Returns how many bytes of `out` are the encoded intent.
pub fn encode(out: &mut [u8; 128]) -> usize {
    let args = UpdateStagingAdvancedArgs {
        candidate_id: 1,
        from_state: 1,
        to_state: 2,
    };
    // `0` is the tick: this is not running on a node, so there is no clock to read.
    emit_update_staging_advanced(&args, 0, out).expect("emit ok")
    // `out[..n]` are the encoded bytes.
}
