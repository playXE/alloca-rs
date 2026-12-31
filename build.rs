fn main() {
    let mut builder = cc::Build::new();
    // Keep the compiler's stack probes on so a too-large alloca hits the guard page
    // instead of moving the stack pointer over it without touching it.
    builder.flag_if_supported("-fstack-clash-protection");
    (if option_env!("CC") == Some("clang") {
        builder.flag("-flto")
    } else {
        &mut builder
    })
    .file("alloca.c")
    .opt_level(2)
    .compile("calloca");
}
