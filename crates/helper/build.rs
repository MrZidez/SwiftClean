fn main() {
    println!("cargo:rerun-if-changed=helper.manifest");
    println!("cargo:rerun-if-changed=helper.rc");
    embed_resource::compile("helper.rc", std::iter::empty::<&str>());
}
