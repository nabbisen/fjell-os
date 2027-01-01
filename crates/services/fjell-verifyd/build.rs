fn main() {
    let target = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if target == "riscv64" {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-arg=-T{dir}/link.ld");
    }
    println!("cargo:rerun-if-changed=link.ld");

    // There is no key here. RFC-v0.17-001's step that embedded `provision/dev-trust-anchor.key` was removed (RFC-0.57-012 D8, E-212):
    // nothing on a node reads a key, so a key built into this image would have changed no check and would have sat in a file that the
    // repository tracks. It comes back with the check that uses it, and with a test that the command that makes it and the check that
    // reads it meet.
}
