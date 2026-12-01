fn main() {
    for file in ["assets/tifs.rc", "assets/tifs.ico", "assets/tifs.manifest"] {
        println!("cargo:rerun-if-changed={file}");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/tifs.rc", embed_resource::NONE)
            .manifest_required()
            .expect("compile Tifs Windows resources");
    }
}
