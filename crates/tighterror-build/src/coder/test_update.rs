use crate::{CodegenOptions, errors::kind::FAILED_TO_READ_OUTPUT_FILE};
use std::fs;

const SPEC: &str = "module errors { category General { error BAD_ARG; }; }";

// Checks that update mode reports an output file that it fails to read as a
// read failure, and leaves the file as it is. It simulates an output path
// that names a binary file by mistake.
#[test]
fn test_update_reports_an_unreadable_output_file() {
    // a specification, and an output file that isn't valid UTF-8
    let tmp = tempfile::tempdir().expect("temporary directory is created");
    let spec = tmp.path().join("tighterror.kdl");
    let output = tmp.path().join("errors.rs");
    let data = [0xff, 0xfe, 0x00];
    fs::write(&spec, SPEC).expect("specification is written");
    fs::write(&output, data).expect("output file is written");

    // update the output file, which reads it first
    let res = CodegenOptions::new()
        .spec(spec)
        .output(output.clone())
        .update(true)
        .codegen();

    // the error names the read, and the file keeps its data
    assert_eq!(
        res.expect_err("update fails").kind(),
        FAILED_TO_READ_OUTPUT_FILE
    );
    assert_eq!(fs::read(&output).expect("output file is readable"), data);
}

// Checks that an update keeps the permissions of the output file. It
// simulates a generated file that a group may read.
#[cfg(unix)]
#[test]
fn test_update_keeps_the_permissions_of_the_output_file() {
    use std::os::unix::fs::PermissionsExt;

    // a specification, and an output file with other code and its own mode
    let tmp = tempfile::tempdir().expect("temporary directory is created");
    let spec = tmp.path().join("tighterror.kdl");
    let output = tmp.path().join("errors.rs");
    fs::write(&spec, SPEC).expect("specification is written");
    fs::write(&output, "").expect("output file is written");
    fs::set_permissions(&output, fs::Permissions::from_mode(0o640)).expect("mode is set");

    // update the output file, which replaces it
    CodegenOptions::new()
        .spec(spec)
        .output(output.clone())
        .update(true)
        .codegen()
        .expect("update succeeds");

    // the file has the new code and the old mode
    let code = fs::read_to_string(&output).expect("output file is readable");
    let mode = fs::metadata(&output)
        .expect("output file exists")
        .permissions()
        .mode();
    assert!(code.contains("BAD_ARG"));
    assert_eq!(mode & 0o777, 0o640);
}
