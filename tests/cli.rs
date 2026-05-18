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

#[test]
fn run_with_args_in_from_file_missing_args() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.3").arg("in").arg("-f").assert().failure();
}

#[test]
fn run_with_args_in_from_file_correct_args_invalid_path() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.3")
        .arg("in")
        .arg("-f")
        .arg("/junk/location")
        .assert()
        .failure();
}

#[test]
// No match on a valid file prints nothing
fn run_with_args_in_from_file_correct_args_valid_file_no_match() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("10.1.2.3")
        .arg("in")
        .arg("-f")
        .arg("tests/files/short.txt")
        .assert()
        .success()
        .stdout("");
}

#[test]
fn run_with_args_in_from_file_correct_args_valid_file_match() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("51.85.1.2")
        .arg("in")
        .arg("-f")
        .arg("tests/files/short.txt")
        .assert()
        .success()
        .stdout("51.85.1.2 is in 51.85.0.0/16\n");

    // Last value in a long list of values
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("35.71.108.1")
        .arg("in")
        .arg("-f")
        .arg("tests/files/long.txt")
        .assert()
        .success()
        .stdout("35.71.108.1 is in 35.71.108.0/24\n");
}

#[test]
fn run_with_args_in_from_file_correct_args_invalid_file_match() {
    let mut cmd = Command::cargo_bin("ipcalcr").unwrap();
    cmd.arg("51.85.1.2")
        .arg("in")
        .arg("-f")
        .arg("tests/files/junkvalues.txt")
        .assert()
        .failure();
}
