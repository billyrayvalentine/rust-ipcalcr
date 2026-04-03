use assert_cmd::Command;

#[test]
fn runs_no_args() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.assert().failure();
}

#[test]
fn runs_with_too_many_args() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.4/5").arg("foo").assert().failure();
}

#[test]
fn runs_with_arg_help() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("-h").assert().success();
}

#[test]
fn runs_with_arg_version() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("-v").assert().success();
}

#[test]
fn runs_with_invalid_cidr() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("foo").assert().failure();
}

#[test]
fn runs_with_valid_cidr() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.4/5").assert().success();
}

#[test]
fn runs_with_args_in_network_missing() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("5.60.126.126").arg("in").assert().failure();
}

#[test]
fn runs_with_args_in_network_valid_true() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("5.60.126.126")
        .arg("in")
        .arg("5.60.96.0/19")
        .assert()
        .success();
}

#[test]
fn runs_with_args_in_network_valid_true_stdout() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("5.60.126.126")
        .arg("in")
        .arg("5.60.96.0/19")
        .assert()
        .success()
        .stdout("true\n");
}

#[test]
fn runs_with_args_in_network_valid_false() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.104")
        .arg("in")
        .arg("10.1.2.96/29")
        .assert()
        .success();
}

#[test]
fn runs_with_args_in_network_valid_false_stdout() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.104")
        .arg("in")
        .arg("10.1.2.96/29")
        .assert()
        .success()
        .stdout("false\n");
}

#[test]
fn runs_with_args_in_network_invalid_ipaddress() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("FOO")
        .arg("in")
        .arg("5.60.96.0/19")
        .assert()
        .failure();
}

#[test]
fn runs_with_args_in_network_invalid_cidr() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.3").arg("in").arg("BAR").assert().failure();
}
