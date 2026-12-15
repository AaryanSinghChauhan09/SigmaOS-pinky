// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `pinky` port — faithful to GNU coreutils pinky:
//! getopt_long("sfwiqbhlp") with permutation, short format (default) and
//! long format (-l), the heading/fullname/idle/where/project/plan toggles,
//! and GNU 9.4 help/version/diagnostic texts.

use sigmaos_pinky::*;
use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

const OPTSTRING: &str = "sfwiqbhlp";
const PROG: &str = "pinky";

struct LongOpt {
    name: &'static str,
    val: i32,
}

const HELP_OPT: i32 = 1001;
const VERSION_OPT: i32 = 1002;
const LONGOPTS: &[LongOpt] = &[
    LongOpt {
        name: "help",
        val: HELP_OPT,
    },
    LongOpt {
        name: "version",
        val: VERSION_OPT,
    },
];

const VERSION: &str = "pinky (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by Joseph Arceneaux, David MacKenzie, and Kaveh Ghazi.\n";

#[derive(Default)]
struct Opts {
    do_short_format: bool,
    include_heading: bool,
    include_fullname: bool,
    include_idle: bool,
    include_where: bool,
    include_project: bool,
    include_plan: bool,
    include_home_and_shell: bool,
}

impl Opts {
    fn new() -> Self {
        Self {
            do_short_format: true,
            include_heading: true,
            include_fullname: true,
            include_idle: true,
            include_where: true,
            include_project: true,
            include_plan: true,
            include_home_and_shell: true,
        }
    }
}

fn prog() -> String {
    std::env::args().next().unwrap_or_else(|| PROG.to_string())
}

fn usage(status: i32) -> ! {
    if status != 0 {
        eprintln!("Try '{} --help' for more information.", prog());
    } else {
        print!("{}", help_text());
    }
    std::process::exit(status);
}

fn help_text() -> String {
    format!(
        concat!(
            "Usage: {0} [OPTION]... [USER]...\n",
            "\n",
            "  -l              produce long format output for the specified USERs\n",
            "  -b              omit the user's home directory and shell in long format\n",
            "  -h              omit the user's project file in long format\n",
            "  -p              omit the user's plan file in long format\n",
            "  -s              do short format output, this is the default\n",
            "  -f              omit the line of column headings in short format\n",
            "  -w              omit the user's full name in short format\n",
            "  -i              omit the user's full name and remote host in short format\n",
            "  -q              omit the user's full name, remote host and idle time\n",
            "                  in short format\n",
            "      --help        display this help and exit\n",
            "      --version     output version information and exit\n",
            "\n",
            "A lightweight 'finger' program;  print user information.\n",
            "The utmp file will be {1}.\n",
            "\n",
            "GNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n",
            "Full documentation <https://www.gnu.org/software/coreutils/pinky>\n",
            "or available locally via: info '(coreutils) pinky invocation'\n",
        ),
        prog(),
        UTMP_FILE
    )
}

fn opt_error(msg: &str) -> ! {
    eprintln!("{}: {msg}", prog());
    usage(1);
}

/// getopt_long with permutation: options collected in encounter order,
/// non-options accumulate as operands.
fn parse_args(args: &[OsString], o: &mut Opts) -> Vec<OsString> {
    let mut operands: Vec<OsString> = Vec::new();
    let mut i = 0;
    let mut end_opts = false;
    while i < args.len() {
        let arg = args[i].to_string_lossy().into_owned();
        if end_opts || !arg.starts_with('-') || arg == "-" {
            operands.push(args[i].clone());
            i += 1;
            continue;
        }
        if arg == "--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, has_eq) = match long.split_once('=') {
                Some((n, _)) => (n, true),
                None => (long, false),
            };
            let matches: Vec<&LongOpt> = LONGOPTS
                .iter()
                .filter(|lo| lo.name.starts_with(name))
                .collect();
            // glibc getopt_long reports the raw "--name=value" text for
            // unrecognized/ambiguous options, the resolved name otherwise.
            let lo = if matches.len() == 1 {
                matches[0]
            } else if matches.is_empty() {
                opt_error(&format!("unrecognized option '--{long}'"));
            } else if let Some(exact) = matches.iter().find(|lo| lo.name == name) {
                exact
            } else {
                let list = matches
                    .iter()
                    .map(|lo| format!("'--{}'", lo.name))
                    .collect::<Vec<_>>()
                    .join(" ");
                opt_error(&format!(
                    "option '--{long}' is ambiguous; possibilities: {list}"
                ));
            };
            if has_eq {
                opt_error(&format!("option '--{}' doesn't allow an argument", lo.name));
            }
            match lo.val {
                HELP_OPT => {
                    print!("{}", help_text());
                    std::process::exit(0);
                }
                VERSION_OPT => {
                    print!("{VERSION}");
                    std::process::exit(0);
                }
                _ => unreachable!(),
            }
        }
        for c in arg[1..].chars() {
            if !OPTSTRING.contains(c) {
                opt_error(&format!("invalid option -- '{c}'"));
            }
            apply_short(o, c);
        }
        i += 1;
    }
    operands
}

fn apply_short(o: &mut Opts, c: char) {
    match c {
        's' => o.do_short_format = true,
        'l' => o.do_short_format = false,
        'f' => o.include_heading = false,
        'w' => o.include_fullname = false,
        'i' => {
            o.include_fullname = false;
            o.include_where = false;
        }
        'q' => {
            o.include_fullname = false;
            o.include_where = false;
            o.include_idle = false;
        }
        'h' => o.include_project = false,
        'p' => o.include_plan = false,
        'b' => o.include_home_and_shell = false,
        _ => unreachable!(),
    }
}

/// print_entry: one short-format line for a utmp record.
fn print_entry(e: &UtEntry, o: &Opts, hard: bool, now: i64) {
    let (mesg, atime) = tty_stat(&e.line);

    let mut out = String::new();
    out.push_str(&pad8(&e.user));

    if o.include_fullname {
        match getpwnam(&e.user) {
            None => out.push_str(&format!(" {}", right19("        ???"))),
            Some(pw) => {
                let full = create_fullname(&pw.name, &pw.gecos);
                out.push_str(&format!(" {}", pad19_trunc(&full)));
            }
        }
    }

    out.push(' ');
    out.push(mesg);
    out.push_str(&pad8(&e.line));

    if o.include_idle {
        let idle = if atime != 0 {
            idle_string(atime, now)
        } else {
            "?????".to_string()
        };
        out.push_str(&format!(" {:<6}", idle));
    }

    out.push_str(&format!(" {}", time_string(e.tv_sec, hard)));

    if o.include_where && !e.host.is_empty() {
        let mut host_part = e.host.as_str();
        let mut display: Option<&str> = None;
        if let Some(i) = host_part.find(':') {
            display = Some(&host_part[i + 1..]);
            host_part = &host_part[..i];
        }
        let host = if !host_part.is_empty() {
            canon_host(host_part).unwrap_or_else(|| host_part.to_string())
        } else {
            host_part.to_string()
        };
        out.push(' ');
        out.push_str(&host);
        if let Some(d) = display {
            out.push(':');
            out.push_str(d);
        }
    }

    println!("{out}");
}

/// print_heading: the column header line.
fn print_heading(o: &Opts, tw: usize) {
    let mut out = format!("{:<8}", "Login");
    if o.include_fullname {
        out.push_str(&format!(" {:<19}", "Name"));
    }
    out.push_str(&format!(" {:<9}", " TTY"));
    if o.include_idle {
        out.push_str(&format!(" {:<6}", "Idle"));
    }
    out.push_str(&format!(" {:<width$}", "When", width = tw));
    if o.include_where {
        out.push_str(" Where");
    }
    println!("{out}");
}

/// %-Ns left-justify min width N bytes, full string when longer — used
/// for the long-format Directory field.
fn pad_left(s: &str, n: usize) -> String {
    if s.len() < n {
        format!("{s}{}", " ".repeat(n - s.len()))
    } else {
        s.to_string()
    }
}

/// print_long_entry: verbose finger-style entry for one user name.
fn print_long_entry(name: &str, o: &Opts) {
    let pw = getpwnam(name);

    print!("Login name: ");
    print!("{:<28}", name);
    print!("In real life: ");

    let Some(pw) = pw else {
        println!(" ???");
        return;
    };
    let full = create_fullname(&pw.name, &pw.gecos);
    println!(" {full}");

    if o.include_home_and_shell {
        print!("Directory: ");
        print!("{}", pad_left(&pw.dir, 29));
        print!("Shell: ");
        println!(" {}", pw.shell);
    }

    if o.include_project {
        let path = format!("{}/.project", pw.dir);
        if let Ok(data) = std::fs::read(&path) {
            print!("Project: ");
            let _ = std::io::stdout().write_all(&data);
        }
    }

    if o.include_plan {
        let path = format!("{}/.plan", pw.dir);
        if let Ok(data) = std::fs::read(&path) {
            println!("Plan:");
            let _ = std::io::stdout().write_all(&data);
        }
    }

    println!();
}

fn scan_entries(entries: &[UtEntry], names: &[OsString], o: &Opts, hard: bool, now: i64) {
    let tw = time_format_width(hard);
    if o.include_heading {
        print_heading(o, tw);
    }
    for e in entries {
        if !is_user_process_pub(e) {
            continue;
        }
        if !names.is_empty() {
            let matched = names.iter().any(|n| n.to_string_lossy() == e.user);
            if !matched {
                continue;
            }
        }
        print_entry(e, o, hard, now);
    }
}

fn is_user_process_pub(e: &UtEntry) -> bool {
    e.ut_type == USER_PROCESS && !e.user.is_empty()
}

fn main() -> ExitCode {
    let mut o = Opts::new();
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let names = parse_args(&args, &mut o);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    // setlocale(LC_ALL, "") equivalent for time formatting: the libc
    // strftime/localtime calls already honor the process locale once set.
    unsafe {
        let empty = std::ffi::CString::new("").unwrap();
        libc::setlocale(libc::LC_ALL, empty.as_ptr());
    }

    let hard = hard_time_locale();

    if !o.do_short_format && names.is_empty() {
        eprintln!(
            "{}: no username specified; at least one must be specified when using -l",
            prog()
        );
        usage(1);
    }

    if o.do_short_format {
        let entries = read_utmp(UTMP_FILE, true);
        scan_entries(&entries, &names, &o, hard, now);
    } else {
        for n in &names {
            print_long_entry(&n.to_string_lossy(), &o);
        }
    }

    let _ = flush_stdout();
    ExitCode::SUCCESS
}
