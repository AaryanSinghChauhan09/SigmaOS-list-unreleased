use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lu-test-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    // pkg-a: single UNRELEASED entry with maintainer line
    fs::create_dir_all(dir.join("pkg-a/debian")).unwrap();
    fs::write(
        dir.join("pkg-a/debian/changelog"),
        "pkg-a (1.0-1) UNRELEASED; urgency=low\n\n  * change\n\n -- Maintainer <m@x>  Mon, 01 Jan 2024 00:00:00 +0000\n",
    )
    .unwrap();
    // pkg-b: released only
    fs::create_dir_all(dir.join("pkg-b/debian")).unwrap();
    fs::write(
        dir.join("pkg-b/debian/changelog"),
        "pkg-b (1.0) unstable; urgency=low\n\n -- x\n",
    )
    .unwrap();
    // pkg-c: two UNRELEASED stanzas
    fs::create_dir_all(dir.join("pkg-c/debian")).unwrap();
    fs::write(
        dir.join("pkg-c/debian/changelog"),
        "pkg-c (1.0-1) UNRELEASED; urgency=low\n\n  * c1\n\npkg-c (1.0-2) UNRELEASED; urgency=low\n\n  * c2\n\n -- x\n",
    )
    .unwrap();
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> (String, String, i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_list-unreleased"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("spawn list-unreleased");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn lists_only_unreleased_packages() {
    // Arrange
    let dir = fixture("lists_only_unreleased_packages");
    // Act
    let (out, _err, code) = run(&dir, &[]);
    // Assert
    assert_eq!(code, 0);
    assert!(out.contains("pkg-a"));
    assert!(!out.contains("pkg-b"));
}

#[test]
fn changelog_mode_prints_entry() {
    // Arrange
    let dir = fixture("changelog_mode_prints_entry");
    // Act
    let (out, _err, code) = run(&dir, &["-c"]);
    // Assert
    assert_eq!(code, 0);
    assert!(out.contains("pkg-a (1.0-1) UNRELEASED"));
    assert!(out.contains("===================="));
    assert!(out.contains("ERROR: changelog has more than one UNRELEASED entry!"));
}

#[test]
fn no_recurse_limits_depth() {
    // Arrange — pkg-a sits at depth 1 with debian/changelog directly
    let dir = fixture("no_recurse_limits_depth");
    fs::create_dir_all(dir.join("outer/inner/debian")).unwrap();
    fs::write(
        dir.join("outer/inner/debian/changelog"),
        "inner (1) UNRELEASED\n",
    )
    .unwrap();
    // Act
    let (out, _err, _code) = run(&dir, &["-R"]);
    // Assert — inner (depth 2) is not listed, top-level ones are
    assert!(!out.contains("outer/inner"));
}

#[test]
fn unrecognized_option_exits_1() {
    // Arrange / Act
    let dir = fixture("unrecognized_option_exits_1");
    let (_out, _err, code) = run(&dir, &["-z"]);
    // Assert
    assert_eq!(code, 1);
    let (out, _, _) = run(&dir, &["-z"]);
    assert!(out.contains("unrecognized argument '-z'"));
}

#[test]
fn missing_path_reports_find_error_but_exits_0() {
    // Arrange / Act
    let dir = fixture("missing_path_reports_find_error_but_exits_0");
    let (out, err, code) = run(&dir, &["/definitely/missing/path"]);
    // Assert
    assert_eq!(code, 0);
    assert!(err.contains("find: ‘/definitely/missing/path’: No such file or directory"));
    // empty result still emits a blank line on stdout
    assert_eq!(out, "\n");
}

#[test]
fn empty_result_emits_blank_line() {
    // Arrange — pkg-b only has released changelog
    let dir = fixture("empty_result_emits_blank_line");
    fs::remove_dir_all(dir.join("pkg-a")).unwrap();
    fs::remove_dir_all(dir.join("pkg-c")).unwrap();
    // Act
    let (out, _err, code) = run(&dir, &["pkg-b"]);
    // Assert
    assert_eq!(code, 0);
    assert_eq!(out, "\n");
}
