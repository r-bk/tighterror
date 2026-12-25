use tighterror_build::CodegenOptions;

fn main() {
    println!("cargo:rerun-if-changed=tighterror.kdl");
    env_logger::builder().init();
    let out_dir = std::env::var("OUT_DIR").unwrap();
    CodegenOptions::new()
        .output(out_dir)
        .test(true)
        .codegen()
        .expect("codegen failed");
}
