use cc;
fn main() {
    // println!("cargo::rustc-link-search=.");
    cc::Build::new()
        .file("c_to_r.c")
        .compile("clib");
    println!("cargo:rustc-link-search=.");
    println!("cargo:rustc-link-lib=clib");
    // println!("cargo::rustc-link-lib=clib");
}