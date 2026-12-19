// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! list-unreleased-compatible scanner for `debian/changelog` UNRELEASED entries.

use std::fs;
use std::io::{self, Write};
use std::process::{Command, Stdio};

/// VCS dirs excluded by the reference `find ... ! -regex` filter. GNU
/// find `-regex` requires a full-path match, so these literals only ever
/// exclude a search root literally named e.g. `.git` — replicated exactly.
const VCS_DIRS: [&str; 7] = [".svn", ".hg", ".git", ".bzr", "_darcs", "_MTN", "CVS"];

fn is_vcs_excluded(path: &str) -> bool {
    VCS_DIRS.contains(&path)
}

/// find-style error line: `find: ‘PATH’: MESSAGE`
fn find_error(path: &str, err: &io::Error) {
    // Rust io::Error Display is "Permission denied (os error 13)" —
    // strip the " (os error N)" suffix.
    let s = err.to_string();
    let msg = s.split(" (os error").next().unwrap_or(&s);
    let _ = writeln!(io::stderr(), "find: ‘{}’: {}", path, msg);
}

/// Recursive (or `-maxdepth 1`) `find "$path" -type d` emitting paths
/// exactly as GNU find does: root as typed, children joined to the
/// slash-stripped root.
fn find_dirs(root: &str, recurse: bool) -> Vec<String> {
    let mut out = vec![root.to_string()];
    let base = root.trim_end_matches('/');
    let base = if base.is_empty() { "/" } else { base };

    // Stack of (emitted path, fs path to read). Children are emitted
    // joined to the parent's slash-stripped emitted path, matching GNU
    // find's `dir/entry` construction.
    let mut stack = vec![(base.to_string(), base.to_string())];
    while let Some((emitted, fs_path)) = stack.pop() {
        let rd = match fs::read_dir(&fs_path) {
            Ok(r) => r,
            Err(e) => {
                find_error(&emitted, &e);
                continue;
            }
        };
        for entry in rd.flatten() {
            // Dirent::file_type does not follow symlinks — matches
            // find's default `-type d` (no -L).
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if !is_dir {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let stripped = emitted.trim_end_matches('/');
            let stripped = if stripped.is_empty() { "/" } else { stripped };
            let child = if stripped.ends_with('/') {
                format!("{}{}", stripped, name)
            } else {
                format!("{}/{}", stripped, name)
            };
            out.push(child.clone());
            if recurse {
                stack.push((child.clone(), child));
            }
        }
    }
    out
}

/// Sort via the system `sort` so locale collation matches the reference
/// byte-for-byte.
fn sort_lines(lines: &[String]) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }
    let mut child = Command::new("sort")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn sort");
    {
        let mut stdin = child.stdin.take().unwrap();
        for l in lines {
            let _ = writeln!(stdin, "{}", l);
        }
    }
    let out = child.wait_with_output().expect("wait sort");
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().map(|s| s.to_string()).collect()
}

/// get_list: find dirs, drop VCS-excluded paths, check
/// `debian/changelog` first line for UNRELEASED, sort. The reference
/// runs `for dir in $(find ...)` — IFS word-splitting mangles paths
/// containing whitespace; replicated here.
fn get_list(path: &str, recurse: bool) -> Vec<String> {
    let found = find_dirs(path, recurse);
    let mut hits = Vec::new();
    for dir in found.join("\n").split_whitespace() {
        if is_vcs_excluded(dir) {
            continue;
        }
        let changelog = format!("{}/debian/changelog", dir);
        if let Ok(first) = read_first_line(&changelog) {
            if first.contains("UNRELEASED") {
                hits.push(dir.to_string());
            }
        }
    }
    sort_lines(&hits)
}

fn read_first_line(path: &str) -> io::Result<String> {
    let data = fs::read(path)?;
    let end = data.iter().position(|&b| b == b'\n').unwrap_or(data.len());
    Ok(String::from_utf8_lossy(&data[..end]).into_owned())
}

fn read_lines(path: &str) -> Vec<String> {
    match fs::read(path) {
        Ok(data) => String::from_utf8_lossy(&data)
            .split_inclusive('\n')
            .map(|s| s.trim_end_matches('\n').to_string())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// `grep "^[^ ]" | head -n2 | grep -c UNRELEASED`
fn unreleased_header_count(lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|l| !l.is_empty() && !l.starts_with(' '))
        .take(2)
        .filter(|l| l.contains("UNRELEASED"))
        .count()
}

/// `sed -n "1,/^ --/p"`: lines 1..=first line starting with " --".
fn sed_1_to_dashdash(lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for l in lines {
        out.push(l.clone());
        if l.starts_with(" --") {
            break;
        }
    }
    out
}

/// `sed -n "/^[^ ].*UNRELEASED/,/^ --/p"`: from the first line that
/// starts with a non-space char and contains UNRELEASED at index >= 1,
/// through the first subsequent " --" line.
fn sed_unreleased_range(lines: &[String]) -> Vec<String> {
    let start = lines.iter().position(|l| {
        !l.is_empty()
            && l.as_bytes()[0] != b' '
            && l.match_indices("UNRELEASED").any(|(i, _)| i >= 1)
    });
    let Some(start) = start else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for l in &lines[start..] {
        out.push(l.clone());
        if l.starts_with(" --") {
            break;
        }
    }
    out
}

/// `sed '2,$s/^\([^ ]\)/\n\1/'`: for output lines 2..end, prepend a
/// newline to lines starting with a non-space char.
fn sed_second_onward(lines: &[String]) -> String {
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        if i >= 1 && !l.is_empty() && l.as_bytes()[0] != b' ' {
            out.push('\n');
        }
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// print_cl: emit the pending changelog entry for `package`.
fn print_cl(package: &str, out: &mut dyn Write) {
    let changelog = format!("{}/debian/changelog", package);
    let lines = read_lines(&changelog);
    if unreleased_header_count(&lines) == 1 {
        let sel = sed_1_to_dashdash(&lines);
        for l in sel {
            let _ = writeln!(out, "{}", l);
        }
    } else {
        let _ = writeln!(out, "ERROR: changelog has more than one UNRELEASED entry!");
        let sel = sed_unreleased_range(&lines);
        let text = sed_second_onward(&sel);
        let _ = out.write_all(text.as_bytes());
    }
}

/// Run list-unreleased; returns process exit code.
pub fn run(args: &[String]) -> i32 {
    let mut do_cl = false;
    let mut recurse = true;
    let mut paths_raw: Vec<String> = Vec::new();

    for arg in args {
        match arg.as_str() {
            // `""` in the reference `case` breaks out of option parsing.
            "" => break,
            "-c" => do_cl = true,
            "-R" => recurse = false,
            // `-*` matches any dash-prefixed arg, including bare "-".
            s if s.starts_with('-') => {
                let _ = writeln!(io::stdout(), "unrecognized argument '{}'", s);
                return 1;
            }
            s => paths_raw.push(s.to_string()),
        }
    }

    // PATHS="${PATHS:+$PATHS }$1" then `for path in $PATHS` — IFS
    // word-splitting over the space-joined list.
    let joined = paths_raw.join(" ");
    let paths: Vec<&str> = if joined.trim().is_empty() {
        vec!["."]
    } else {
        joined.split_whitespace().collect()
    };

    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut first = true;

    for path in paths {
        if !do_cl {
            // `echo "$(get_list "$path" | sed "s:^\./::")"` — an empty
            // result still emits one blank line.
            let dirs = get_list(path, recurse);
            if dirs.is_empty() {
                let _ = writeln!(out);
            } else {
                for dir in dirs {
                    // sed "s:^\./::" — strip one leading "./"
                    let shown = dir.strip_prefix("./").unwrap_or(&dir);
                    let _ = writeln!(out, "{}", shown);
                }
            }
        } else {
            for package in get_list(path, recurse) {
                if !first {
                    let _ = out.write_all(b"\n====================\n\n");
                }
                first = false;
                print_cl(&package, &mut out);
            }
        }
    }
    0
}
