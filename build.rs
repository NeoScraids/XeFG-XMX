fn main() {
    let files = ["entry.cpp", "MfgKernels.cpp", "Log.cpp", "MfgPort/RuntimePayload.cpp"];
    let mut cc = cc::Build::new();
    cc.cpp(true).std("c++20").flag("/EHsc").warnings(false);
    for d in ["UNICODE", "_UNICODE", "NOMINMAX", "WIN32_LEAN_AND_MEAN"] { cc.define(d, None); }
    for f in files { cc.file(format!("port/{f}")); }
    cc.compile("xemfg_port");
    println!("cargo:rustc-link-lib=bcrypt");
    println!("cargo:rerun-if-changed=port");
}
