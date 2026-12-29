//! A person's server in its box: it finds their folder and nothing of
//! anyone else's, and XeLaTeX's box still opens inside it. Needs `bwrap`;
//! without it the test passes having checked nothing.

use std::fs;
use std::path::Path;

#[test]
fn a_boxed_server_finds_its_own_folder_and_no_one_elses() {
    if std::process::Command::new("bwrap")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("no bwrap: nothing checked");
        return;
    }
    let root = std::env::temp_dir().join(format!("dactile-boxed-{}", std::process::id()));
    for d in ["people/ada", "people/baran", "projects/kar", "gate", "dict"] {
        fs::create_dir_all(root.join(d)).unwrap();
        fs::write(root.join(d).join("x"), d).unwrap();
    }
    let root = root.canonicalize().unwrap();
    // A shell in the server's place, to look around.
    let look = |what: &str| {
        let o = dactile_server::boxed::server(
            Path::new("/bin/bash"),
            &[&root.join("people/ada"), &root.join("projects/kar")],
            &[&root.join("dict")],
        )
        .arg("-c")
        .arg(what)
        .current_dir("/")
        .output()
        .unwrap();
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr),
        )
    };
    let at = root.display();
    let (ok, said) = look(&format!(
        "cat {at}/people/ada/x {at}/projects/kar/x {at}/dict/x && echo y > {at}/people/ada/y"
    ));
    assert!(ok, "{said}");
    assert_eq!(
        fs::read_to_string(root.join("people/ada/y")).unwrap(),
        "y\n"
    );
    for hidden in [
        format!("cat {at}/people/baran/x"),
        format!("cat {at}/gate/x"),
        format!("echo y > {at}/dict/x"),
        "cat /etc/passwd".into(),
        // The gate's own environment has its secrets: its process isn't there.
        format!("test -e /proc/{}/environ", std::process::id()),
        "test -n \"$HOME$CARGO_MANIFEST_DIR\"".into(),
    ] {
        assert!(!look(&hidden).0, "{hidden}");
    }
    assert_eq!(look(&format!("ls {at}/people")).1, "ada\n");
    let (ok, said) = look(
        "bwrap --unshare-all --unshare-user --disable-userns --ro-bind /usr /usr \
         --ro-bind-try /lib /lib --ro-bind-try /lib64 /lib64 --ro-bind-try /bin /bin /usr/bin/true",
    );
    assert!(ok, "XeLaTeX's box inside it: {said}");
    fs::remove_dir_all(root).unwrap();
}
