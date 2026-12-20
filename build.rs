use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RUSTC");
    println!("cargo:rerun-if-env-changed=PROFILE");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }

    // Targets such as aarch64-unknown-linux-gnu and x86_64-unknown-linux-musl still
    // invoke GNU ld via `cc`, which lacks `--icf=all`. Point the C compiler driver at
    // the `rust-lld` bundled with the toolchain and enable ICF together here rather
    // than in target rustflags so native host build scripts/proc-macros never receive
    // `--icf=all` while still linked by GNU ld.
    if let Some(gcc_ld) = bundled_gcc_ld_dir() {
        println!("cargo:rustc-link-arg=-fuse-ld=lld");
        println!("cargo:rustc-link-arg=-B{}", gcc_ld.display());
        println!("cargo:rustc-link-arg=-Wl,--icf=all");
    }

    // `panic = "abort"` in [profile.release] makes DWARF unwind tables dead weight,
    // but precompiled libstd objects still carry `.eh_frame`. Discard unwind sections
    // only for the release `grf` binary so dev/test profiles keep unwinding/backtraces.
    if env::var("PROFILE").as_deref() == Ok("release") {
        let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
        let script = out_dir.join("discard_unwind.ld");
        fs::write(
            &script,
            "SECTIONS {\n  /DISCARD/ : { *(.eh_frame .eh_frame.* .eh_frame_hdr .eh_frame_hdr.* .gcc_except_table .gcc_except_table.*) }\n}\nINSERT AFTER .rodata;\n",
        )
        .expect("failed to write discard_unwind.ld");
        println!("cargo:rustc-link-arg-bin=grf=-Wl,--no-eh-frame-hdr");
        println!(
            "cargo:rustc-link-arg-bin=grf=-Wl,--script={}",
            script.display()
        );
    }
}

fn bundled_gcc_ld_dir() -> Option<PathBuf> {
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc)
        .args(["--print", "sysroot"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let sysroot = PathBuf::from(String::from_utf8(output.stdout).ok()?.trim());
    let host = env::var("HOST").ok()?;
    let target = env::var("TARGET").ok()?;
    for triple in [host, target] {
        let dir = sysroot
            .join("lib")
            .join("rustlib")
            .join(triple)
            .join("bin")
            .join("gcc-ld");
        if dir.join("ld.lld").is_file() {
            return Some(dir);
        }
    }
    None
}
