use std::{
    env,
    fs::{self, File},
    path::Path,
};

fn main() {
    do_codegen("universalis-v2", "universalis_v2");
}

// based on progenitor's `build.rs` example
fn do_codegen(from: &str, to: &str) {
    let out_dir = Path::new(&env::var("OUT_DIR").unwrap()).to_path_buf();

    let src = format!("openapi/{from}.json");
    let src_patch = format!("openapi/{from}.json-patch");
    println!("cargo:rerun-if-changed={src}");
    println!("cargo:rerun-if-changed={src_patch}");

    let file = File::open(src).expect("openapi spec file should be present");
    let mut spec_data: serde_json::Value = serde_json::from_reader(file).unwrap();
    let patch_file = File::open(src_patch).expect("openapi spec file should be present");
    let patch: json_patch::Patch = serde_json::from_reader(patch_file).unwrap();

    json_patch::patch(&mut spec_data, &patch).unwrap();

    let spec = serde_json::from_value(spec_data).unwrap();
    let mut generator = progenitor::Generator::default();

    let tokens = generator
        .generate_tokens(&spec)
        .expect("openapi spec should be valid, and should be accepted by progenitor");
    let ast = syn::parse2(tokens).unwrap();
    let content = prettyplease::unparse(&ast);

    let codegen_out_dir = out_dir.join("codegen");
    fs::create_dir_all(&codegen_out_dir).unwrap();
    fs::write(codegen_out_dir.join(to).with_added_extension("rs"), content).unwrap();
}
