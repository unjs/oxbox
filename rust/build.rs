fn main() {
    napi_build::setup();
    // Function signature mismatches (libc vs emnapi ABI) are only warnings but break the module
    println!("cargo:rustc-link-arg-cdylib=--fatal-warnings");
}
