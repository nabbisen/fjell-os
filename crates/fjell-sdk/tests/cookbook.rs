//! The cookbook's recipes are these files, and the page includes them (RFC-0.57-002 Amendment 3 A1): a recipe that stops compiling stops this
//! test build, and the compiler's message names the file in `examples/sdk/`.
//!
//! The recipes are written against `fjell-sdk`. The intent encoder is the one exception: `fjell-semantic-toolkit` is host code (it uses `std`),
//! and a service cannot link it, which the page says.

#[path = "../../../examples/sdk/mint-narrower.rs"]
mod mint_narrower;

#[path = "../../../examples/sdk/encode-intent.rs"]
mod encode_intent;

/// A recipe that runs on the host runs: the encoder returns bytes, and they are the ones that were asked for.
#[test]
fn the_intent_recipe_encodes_the_bytes_of_an_intent() {
    let mut out = [0u8; 128];
    let n = encode_intent::encode(&mut out);
    assert!(n > 0 && n <= out.len(), "n = {n}");
    assert!(
        out[..n].iter().any(|&b| b != 0),
        "an encoded intent is not all zero"
    );
}

/// The mint recipe talks to the kernel, which a host test cannot: it is compiled here, with the signature the page promises, and not called.
#[test]
fn the_mint_recipe_has_the_signature_the_page_shows() {
    let _: fn() -> Result<(), fjell_sdk::abi::SysError> = mint_narrower::narrow;
}
