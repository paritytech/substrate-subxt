// Copyright 2019-2026 Parity Technologies (UK) Ltd.
// This file is dual-licensed as Apache-2.0 or GPL-3.0.
// see LICENSE for license details.

//! Integration tests for the metadata CLI command.

use std::{fs, path::Path, process::Command};

#[test]
fn invalid_format_preserves_existing_output_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let output_file = temp_dir.path().join("metadata.scale");
    let original = b"existing metadata";
    fs::write(&output_file, original).unwrap();

    let input_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/polkadot_metadata_small.scale");
    let output = Command::new(env!("CARGO_BIN_EXE_subxt"))
        .args(["metadata", "--file"])
        .arg(input_file)
        .args(["--format", "invalid", "--output-file"])
        .arg(&output_file)
        .output()
        .unwrap();

    assert_eq!(fs::read(&output_file).unwrap(), original);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("invalid value") && stderr.contains("--format"),
        "{stderr}"
    );
}
