// SPDX-License-Identifier: GPL-3.0-or-later
//! AAA integration tests for SigmaOS-pinky.

use sigmaos_pinky::*;
use std::process::Command;

fn pinky(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_pinky"))
        .args(args)
        .output()
        .expect("spawn pinky")
}

// ---------- unit: formatting helpers ----------

#[test]
fn test_pad8_pads_short_and_keeps_long() {
    assert_eq!(pad8("root"), "root    ");
    assert_eq!(pad8("averylongname"), "averylongname");
    assert_eq!(pad8("exactly8"), "exactly8");
}

#[test]
fn test_create_fullname_ampersand_and_comma() {
    assert_eq!(
        create_fullname("john", "John & Smith,Room"),
        "John John Smith"
    );
    assert_eq!(create_fullname("JOHN", "& doe"), "JOHN doe");
    assert_eq!(create_fullname("bob", "no comma here"), "no comma here");
    assert_eq!(create_fullname("ann", "& &"), "Ann Ann");
}

#[test]
fn test_idle_string_thresholds() {
    assert_eq!(idle_string(1000, 1030), "     "); // <60s
    assert_eq!(idle_string(1000, 1000 + 3661), "01:01"); // <1 day
    assert_eq!(idle_string(1000, 1000 + 3 * 86400), "3d");
    assert_eq!(idle_string(0, 9999), "?????");
}

#[test]
fn test_tty_stat_missing_dev() {
    let (mesg, atime) = tty_stat("definitely-not-a-tty-xyz");
    assert_eq!(mesg, '?');
    assert_eq!(atime, 0);
}

#[test]
fn test_right19_and_pad19_trunc() {
    assert_eq!(right19("        ???"), "                ???");
    assert_eq!(pad19_trunc("short"), "short              ");
    assert_eq!(
        pad19_trunc("0123456789012345678901234"),
        "0123456789012345678"
    );
}

// ---------- CLI: exit codes and streams ----------

#[test]
fn test_short_format_heading_and_rows() {
    let out = pinky(&[]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("Login"));
    assert!(stdout.contains("TTY"));
    assert!(stdout.contains("When"));
}

#[test]
fn test_no_heading_with_f() {
    let out = pinky(&["-f"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.starts_with("Login"));
}

#[test]
fn test_long_format_requires_user() {
    let out = pinky(&["-l"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("no username specified"));
}

#[test]
fn test_long_format_known_user() {
    let out = pinky(&["-l", "root"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Login name: root"));
    assert!(stdout.contains("In real life:"));
    assert!(stdout.contains("Directory:"));
    assert!(stdout.contains("Shell:"));
}

#[test]
fn test_long_format_unknown_user() {
    let out = pinky(&["-l", "no_such_user_xyz_123"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("???"));
    assert!(!stdout.contains("Directory:"));
}

#[test]
fn test_unknown_option_fails() {
    let out = pinky(&["-z"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("invalid option"));
}

#[test]
fn test_help_and_version() {
    let h = pinky(&["--help"]);
    assert!(h.status.success());
    assert!(String::from_utf8_lossy(&h.stdout).contains("Usage:"));
    let v = pinky(&["--version"]);
    assert!(v.status.success());
    assert!(String::from_utf8_lossy(&v.stdout).contains("pinky"));
}

#[test]
fn test_q_omits_columns() {
    let full = pinky(&[]);
    let quiet = pinky(&["-q"]);
    assert!(quiet.status.success());
    // -q drops Name/Idle/Where: header is shorter.
    let hq = String::from_utf8_lossy(&quiet.stdout);
    let hf = String::from_utf8_lossy(&full.stdout);
    let hq_head: Vec<&str> = hq.lines().take(1).collect();
    let hf_head: Vec<&str> = hf.lines().take(1).collect();
    assert_ne!(hq_head, hf_head);
}
