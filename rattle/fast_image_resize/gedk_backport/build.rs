use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_RATTLE");
    if env::var_os("CARGO_FEATURE_RATTLE").is_none() {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir
        .join("../../..")
        .canonicalize()
        .expect("resolve repo root");
    let proto_dir = repo_root.join("prototypes");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    for rel in [
        "fast_image_resize/BUILD.bazel",
        "fast_image_resize/src/lib.rt",
        "fast_image_resize/specs/Lib.antt",
        "fast_image_resize/proofs/Lib.antt",
        "fast_image_resize/base/BUILD.bazel",
        "fast_image_resize/base/src/lib.rt",
        "fast_image_resize/base/specs/Lib.antt",
        "fast_image_resize/base/proofs/Invariants.antt",
        "fast_image_resize/base/proofs/Lib.antt",
        "fast_image_resize/opt/BUILD.bazel",
        "fast_image_resize/opt/src/lib.rt",
        "fast_image_resize/opt/specs/Lib.antt",
        "fast_image_resize/opt/proofs/Invariants.antt",
        "fast_image_resize/opt/proofs/Lib.antt",
    ] {
        println!("cargo:rerun-if-changed={}", proto_dir.join(rel).display());
    }

    let status = Command::new("bazel")
        .current_dir(&proto_dir)
        .args([
            "build",
            "//fast_image_resize:fast_image_resize_bridge",
            "//fast_image_resize/base:fast_image_resize_base",
            "//fast_image_resize/opt:fast_image_resize_opt",
            "//fast_image_resize:libfast_image_resize_rattle.so",
        ])
        .status()
        .expect("invoke bazel build //fast_image_resize:libfast_image_resize_rattle.so");
    assert!(
        status.success(),
        "bazel build //fast_image_resize:libfast_image_resize_rattle.so failed"
    );

    let built_so = proto_dir.join("bazel-bin/fast_image_resize/libfast_image_resize_rattle.so");
    let staged_so = out_dir.join("libfast_image_resize_rattle.so");
    let _ = fs::remove_file(&staged_so);
    fs::copy(&built_so, &staged_so).expect("copy libfast_image_resize_rattle.so");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=dylib=fast_image_resize_rattle");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", out_dir.display());
}
