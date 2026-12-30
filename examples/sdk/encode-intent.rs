use fjell_semantic_toolkit::generated::{UpdateStagingAdvancedArgs, emit_update_staging_advanced};

/// Encodes one intent into `out`. The encoded bytes are the first `n` of it, and `n` is what this returns.
pub fn encode(out: &mut [u8; 128]) -> usize {
    let args = UpdateStagingAdvancedArgs {
        candidate_id: 1,
        from_state: 1,
        to_state: 2,
    };
    // `0` is the tick: this is not running on a node, so there is no clock to read.
    emit_update_staging_advanced(&args, 0, out).expect("emit ok")
}
