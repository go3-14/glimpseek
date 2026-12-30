//! The `glimpseek ocr` command, run as the binary. The download itself is not tested here.

use std::process::Command;

#[test]
fn ocr_lists_its_setup_command() {
    let out = Command::new(env!("CARGO_BIN_EXE_glimpseek"))
        .args(["ocr", "--help"])
        .output()
        .expect("failed to run glimpseek");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("setup"), "{text}");
}
