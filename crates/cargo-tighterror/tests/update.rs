#![cfg(unix)]

use std::{fs, process::Command};

// Checks that a failed update leaves no temporary file behind, and keeps the
// output file as it is. It simulates a full disk with a limit on the size of
// the files that the command writes.
#[test]
fn test_failed_update_removes_the_temporary_file() {
    // a specification, and an output file with other code
    let tmp = tempfile::tempdir().expect("temporary directory is created");
    let spec = "module errors { category General { error BAD_ARG; }; }";
    let code = "// old code";
    fs::write(tmp.path().join("tighterror.kdl"), spec).expect("specification is written");
    fs::write(tmp.path().join("errors.rs"), code).expect("output file is written");

    // update the output file with a limit that is smaller than the new code,
    // and turn off the signal that would stop the command at the limit
    let output = Command::new("sh")
        .args(["-c", "trap '' XFSZ; ulimit -f 1; exec \"$0\" \"$@\""])
        .arg(env!("CARGO_BIN_EXE_cargo-tighterror"))
        .args(["tighterror", "--update", "--output", "errors.rs"])
        .current_dir(tmp.path())
        .env_remove("RUST_LOG")
        .output()
        .expect("command is started");

    // the write fails
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("failed to write"), "{stderr}");

    // only the specification and the old output file are there
    let mut files: Vec<_> = fs::read_dir(tmp.path())
        .expect("directory is readable")
        .map(|entry| entry.expect("entry is readable").file_name())
        .collect();
    files.sort();
    assert_eq!(files, ["errors.rs", "tighterror.kdl"]);
    assert_eq!(
        fs::read_to_string(tmp.path().join("errors.rs")).expect("output file is readable"),
        code
    );
}
