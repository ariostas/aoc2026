use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let is_qemu = env::var_os("CARGO_FEATURE_QEMU").is_some();
    let is_pico2 = env::var_os("CARGO_FEATURE_PICO2").is_some();

    let script = match (is_pico2, is_qemu) {
        (true, false) => "rp235x_riscv.x",
        (false, true) => "qemu_virt.x",
        (true, true) => panic!("Features `pico2` and `qemu` are mutually exclusive; pass `--no-default-features --features qemu`"),
        (false, false) => panic!("Enable either the `pico2` (default) or `qemu` feature"),
    };

    fs::copy(script, out.join(script)).unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rustc-link-arg=--nmagic");
    println!("cargo:rustc-link-arg=-T{}", script);
    println!("cargo:rerun-if-changed=rp235x_riscv.x");
    println!("cargo:rerun-if-changed=qemu_virt.x");
    println!("cargo:rerun-if-changed=build.rs");
}
