// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-pinky core library.
//!
//! Faithful port of the pinky(1) engine: utmp scanning (reuses the
//! readutmp semantics shared with who), the GECOS full-name expansion
//! (`&` substitution), the tty idle-time calculation, the
//! message/last-change stat logic, and the short/long output formats.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

// utmp record type constants (glibc utmp.h).
pub const EMPTY: i16 = 0;
pub const RUN_LVL: i16 = 1;
pub const BOOT_TIME: i16 = 2;
pub const NEW_TIME: i16 = 3;
pub const OLD_TIME: i16 = 4;
pub const INIT_PROCESS: i16 = 5;
pub const LOGIN_PROCESS: i16 = 6;
pub const USER_PROCESS: i16 = 7;
pub const DEAD_PROCESS: i16 = 8;

pub const UTMP_FILE: &str = "/var/run/utmp";

/// One parsed utmp record.
#[derive(Debug, Clone)]
pub struct UtEntry {
    pub ut_type: i16,
    pub pid: i32,
    pub line: String,
    pub id: String,
    pub user: String,
    pub host: String,
    pub e_term: i16,
    pub e_exit: i16,
    pub tv_sec: i64,
}

fn cstr_at(rec: &[u8], off: usize, len: usize) -> String {
    let end = rec[off..off + len]
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(len);
    String::from_utf8_lossy(&rec[off..off + end]).into_owned()
}

fn i16le(b: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([b[off], b[off + 1]])
}
fn i32le(b: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

/// IS_USER_PROCESS: type USER_PROCESS with a non-empty ut_user.
fn is_user_process(e: &UtEntry) -> bool {
    !e.user.is_empty() && e.ut_type == USER_PROCESS
}

/// Parse a utmp-format file into raw records.
fn parse_utmp_file(path: &str) -> io::Result<Vec<UtEntry>> {
    let data = fs::read(path)?;
    const REC: usize = 384;
    let mut out = Vec::new();
    for rec in data.chunks(REC) {
        if rec.len() < REC {
            break;
        }
        out.push(UtEntry {
            ut_type: i16le(rec, 0),
            pid: i32le(rec, 4),
            line: cstr_at(rec, 8, 32),
            id: cstr_at(rec, 40, 4),
            user: cstr_at(rec, 44, 32),
            host: cstr_at(rec, 76, 256),
            e_term: i16le(rec, 332),
            e_exit: i16le(rec, 334),
            tv_sec: i32le(rec, 340) as i64,
        });
    }
    Ok(out)
}

fn pid_alive(pid: i32) -> bool {
    if pid <= 0 {
        return true;
    }
    Path::new(&format!("/proc/{pid}")).exists()
}

fn proc_stat_btime() -> Option<i64> {
    let s = fs::read_to_string("/proc/stat").ok()?;
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("btime ") {
            return rest.trim().parse().ok();
        }
    }
    None
}

/// read_utmp: pinky only requests the USER_PROCESS filter (no pid
/// checks); the Linux boot-time fixups still apply.
pub fn read_utmp(path: &str, user_process_only: bool) -> Vec<UtEntry> {
    let file_is_utmp = path == UTMP_FILE;
    let mut entries = match parse_utmp_file(path) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };

    let mut runlevel_ts: i64 = 0;
    if file_is_utmp {
        for e in &entries {
            if e.user == "runlevel" && e.line == "~" {
                runlevel_ts = e.tv_sec;
            }
        }
    }

    entries.retain(|e| !(user_process_only && !is_user_process(e)));

    if file_is_utmp && !user_process_only {
        for e in entries.iter_mut() {
            if e.ut_type == BOOT_TIME {
                if e.tv_sec <= 60 && runlevel_ts != 0 {
                    e.tv_sec = runlevel_ts;
                }
                break;
            }
        }
        if !entries.iter().any(|e| e.ut_type == BOOT_TIME) {
            if let Some(btime) = proc_stat_btime() {
                entries.push(UtEntry {
                    ut_type: BOOT_TIME,
                    pid: 0,
                    line: "~".into(),
                    id: String::new(),
                    user: "reboot".into(),
                    host: String::new(),
                    e_term: 0,
                    e_exit: 0,
                    tv_sec: btime,
                });
            }
        }
    }
    let _ = pid_alive;
    entries
}

// ---- locale / time ----

/// hard_locale(LC_TIME): true when the LC_TIME locale is not C/POSIX.
pub fn hard_time_locale() -> bool {
    unsafe {
        let p = libc::setlocale(libc::LC_TIME, std::ptr::null());
        if p.is_null() {
            return false;
        }
        let s = std::ffi::CStr::from_ptr(p).to_string_lossy();
        s != "C" && s != "POSIX"
    }
}

/// strftime via libc for the two GNU time formats (locale-aware %b).
pub fn time_string(tv_sec: i64, hard: bool) -> String {
    let fmt = if hard {
        "%Y-%m-%d %H:%M"
    } else {
        "%b %e %H:%M"
    };
    unsafe {
        let t = tv_sec as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            return tv_sec.to_string();
        }
        let mut buf = [0i8; 128];
        let cf = CString::new(fmt).unwrap();
        let n = libc::strftime(
            buf.as_mut_ptr(),
            buf.len(),
            cf.as_ptr(),
            &tm as *const libc::tm,
        );
        if n == 0 {
            return tv_sec.to_string();
        }
        std::ffi::CStr::from_ptr(buf.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

use std::ffi::CString;

pub fn time_format_width(hard: bool) -> usize {
    if hard {
        16
    } else {
        12
    }
}

// ---- tty idle / message state ----

/// pinky_idle_string: blank<60s, HH:MM<1 day, "Nd" otherwise;
/// "?????" when there is no last-change time.
pub fn idle_string(last_change: i64, now: i64) -> String {
    if last_change == 0 {
        return "?????".to_string();
    }
    let idle = now - last_change;
    if idle < 60 {
        return "     ".to_string();
    }
    if idle < (24 * 60 * 60) {
        return format!("{:02}:{:02}", idle / 3600, (idle % 3600) / 60);
    }
    format!("{}d", idle / (24 * 60 * 60))
}

/// stat the tty named by `ut_line`: if the line contains a space, the
/// device name starts after the FIRST space. Absolute names are stat'ed
/// directly; relative names under /dev. Returns (mesg, atime): mesg is
/// ' ' when the tty is group-writable, '*' otherwise, '?' on stat failure.
pub fn tty_stat(line: &str) -> (char, i64) {
    let dev = match line.find(' ') {
        Some(i) => &line[i + 1..],
        None => line,
    };
    if dev.is_empty() {
        return ('?', 0);
    }
    let path = if dev.starts_with('/') {
        dev.to_string()
    } else {
        format!("/dev/{dev}")
    };
    let md = match fs::metadata(&path) {
        Ok(m) => m,
        Err(_) => return ('?', 0),
    };
    use std::os::unix::fs::MetadataExt;
    let mesg = if md.mode() & 0o020 != 0 { ' ' } else { '*' };
    (mesg, md.atime())
}

// ---- passwd / gecos ----

/// getpwnam result fields pinky needs.
#[derive(Debug, Clone)]
pub struct PwEntry {
    pub name: String,
    pub gecos: String,
    pub dir: String,
    pub shell: String,
}

pub fn getpwnam(name: &str) -> Option<PwEntry> {
    unsafe {
        let c = CString::new(name).ok()?;
        let pw = libc::getpwnam(c.as_ptr());
        if pw.is_null() {
            return None;
        }
        let p = &*pw;
        let s = |p: *const libc::c_char| -> String {
            if p.is_null() {
                String::new()
            } else {
                std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        };
        Some(PwEntry {
            name: s(p.pw_name),
            gecos: s(p.pw_gecos),
            dir: s(p.pw_dir),
            shell: s(p.pw_shell),
        })
    }
}

/// create_fullname: GECOS up to the first ',', '&' replaced by the
/// username with its first letter capitalized only when it is lowercase.
pub fn create_fullname(pw_name: &str, gecos: &str) -> String {
    let ge = match gecos.find(',') {
        Some(i) => &gecos[..i],
        None => gecos,
    };
    let mut un = pw_name.to_string();
    if un
        .chars()
        .next()
        .map(|c| c.is_ascii_lowercase())
        .unwrap_or(false)
    {
        un.replace_range(0..1, &un[..1].to_ascii_uppercase());
    }
    let mut out = String::new();
    for ch in ge.chars() {
        if ch == '&' {
            out.push_str(&un);
        } else {
            out.push(ch);
        }
    }
    out
}

/// Truncate a string to at most `max` bytes at a char boundary
/// (printf "%.19s" semantics — bytes, not chars).
pub fn trunc_bytes(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

// ---- output helpers ----

/// printf("%-8s") / full-name variant: pad to width 8 unless the string
/// is already >= 8 BYTES (strnlen semantics — then printed in full).
/// Padding counts bytes like C printf.
pub fn pad8(s: &str) -> String {
    if s.len() < 8 {
        format!("{s}{}", " ".repeat(8 - s.len()))
    } else {
        s.to_string()
    }
}

/// printf("%-19.19s"): left-justify, truncate to 19 bytes, pad to 19.
pub fn pad19_trunc(s: &str) -> String {
    let t = trunc_bytes(s, 19);
    if t.len() < 19 {
        format!("{t}{}", " ".repeat(19 - t.len()))
    } else {
        t
    }
}

/// "%19s" right-justify used for the "        ???" fullname fallback
/// (the msgid is already 11 chars; width counts bytes).
pub fn right19(s: &str) -> String {
    if s.len() >= 19 {
        s.to_string()
    } else {
        format!("{}{}", " ".repeat(19 - s.len()), s)
    }
}

/// canon_host_r: getaddrinfo(AI_CANONNAME) -> canonname or input.
pub fn canon_host(host: &str) -> Option<String> {
    unsafe {
        let c_host = CString::new(host).ok()?;
        let mut hints: libc::addrinfo = std::mem::zeroed();
        hints.ai_flags = libc::AI_CANONNAME;
        let mut res: *mut libc::addrinfo = std::ptr::null_mut();
        let status = libc::getaddrinfo(c_host.as_ptr(), std::ptr::null(), &hints, &mut res);
        if status != 0 || res.is_null() {
            return None;
        }
        let canon = (*res).ai_canonname;
        let out = if canon.is_null() {
            Some(host.to_string())
        } else {
            Some(
                std::ffi::CStr::from_ptr(canon)
                    .to_string_lossy()
                    .into_owned(),
            )
        };
        libc::freeaddrinfo(res);
        out
    }
}

/// Flush stdout like close_stdout: report write errors on failure.
pub fn flush_stdout() -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.flush()
}

pub fn read_stdin_to_end() -> io::Result<Vec<u8>> {
    let mut v = Vec::new();
    io::stdin().lock().read_to_end(&mut v)?;
    Ok(v)
}

/// Silence unused-import warnings for Write used only in main paths.
#[allow(dead_code)]
fn _use_write(_: &mut dyn Write) {}
