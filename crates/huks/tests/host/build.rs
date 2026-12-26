fn main() {
    println!("cargo:rerun-if-changed=stub.c");
    cc::Build::new().file("stub.c").compile("huks_ndk.z");
}
