use std::{env, error::Error, fs, path::PathBuf};

// Generates the code of every test crate, and a module without a prelude
// that includes each generated file. The unit tests are left out, because
// they use the prelude.
fn main() -> Result<(), Box<dyn Error>> {
    // a new test crate is added to the members of the workspace
    println!("cargo:rerun-if-changed=../Cargo.toml");

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let mut modules = String::new();

    for entry in fs::read_dir("..")? {
        let test_crate = entry?;
        let spec = test_crate.path().join("tighterror.kdl");
        if !spec.exists() {
            continue;
        }

        tighterror_build::BuildOptions::new()
            .spec(spec)
            .test(false)
            .build()?;

        // copy the code into the module, because the next build removes the
        // files
        let test_crate = test_crate.file_name().into_string().unwrap();
        for file in fs::read_dir(out_dir.join("tighterror"))? {
            let file = file?.path();
            let module = file.file_stem().unwrap().to_str().unwrap();
            let code = fs::read_to_string(&file)?;
            modules += &format!(
                "#[no_implicit_prelude]
                pub mod {test_crate}_{module} {{
                    #[allow(unused_imports)]
                    use crate::{{derives::*, names::*}};
                    {code}
                }}\n"
            );
        }
    }

    fs::write(out_dir.join("modules.rs"), modules)?;
    Ok(())
}
