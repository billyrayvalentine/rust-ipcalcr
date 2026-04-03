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
fn runs_with_invalid_cidr() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("foo").assert().failure();
}

#[test]
fn runs_with_valid_cidr() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.4/5").assert().success();
}
