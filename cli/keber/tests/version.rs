use std::process::Command;

#[test]
fn version_prints_the_build_and_client_without_connecting() {
    let output = Command::new(env!("CARGO_BIN_EXE_keber"))
        .arg("--version")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "keber {} (tb_client {})\n",
            env!("CARGO_PKG_VERSION"),
            tbclient::CLIENT_VERSION
        )
    );
}

#[test]
fn help_lists_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_keber"))
        .arg("--help")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("--version")
    );
}
