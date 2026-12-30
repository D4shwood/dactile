//! A person's server in a box of its own (`bwrap`): of everyone's folders it
//! finds only theirs and their projects', and of the gate nothing at all.
//! `confine.rs` keeps every path a page sends inside those; this is the wall
//! behind it, for what no one thought of.
//!
//! XeLaTeX's own box (`dactile::build::tex`) opens inside this one, so users
//! are left able to make one: `--disable-userns` is that box's.

use std::path::Path;
use std::process::Command;

/// The memory one person's server, or a program it runs, may take: past it
/// that program stops, not everyone's site.
const MEMORY: &str = "--data=3221225472";

/// `server`, to be started with what `env` says and nothing else of the
/// gate's environment. It writes in `writes`; `reads` are what else it needs.
pub fn server(server: &Path, writes: &[&Path], reads: &[&Path]) -> Command {
    let mut c = Command::new("bwrap");
    c.env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LANG", "C.UTF-8");
    // The network stays: the gate reaches it on this machine's own address.
    c.args([
        "--unshare-user",
        "--unshare-pid",
        "--unshare-ipc",
        "--unshare-uts",
        "--unshare-cgroup-try",
        "--die-with-parent",
        "--new-session",
    ]);
    c.args(["--cap-drop", "ALL"]);
    dactile::build::system(&mut c);
    // Whose lock a play has, and what time it is here.
    for f in ["/etc/hostname", "/etc/localtime"] {
        c.args(["--ro-bind-try", f, f]);
    }
    c.args(["--dev", "/dev", "--proc", "/proc"]);
    c.args(["--size", "1000000000", "--tmpfs", "/tmp"]);
    for r in reads {
        c.arg("--ro-bind-try").arg(r).arg(r);
    }
    for w in writes {
        c.arg("--bind").arg(w).arg(w);
    }
    c.arg("--ro-bind").arg(server).arg("/tmp/dactile-server");
    c.args(["--chdir", "/tmp", "--", "/usr/bin/prlimit", MEMORY]);
    c.args(["--", "/tmp/dactile-server"]);
    c
}
