//! An agent's conversation with the server, over a plays folder of its own.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Agent {
    child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
}

impl Agent {
    fn new(home: &Path, args: &[&str]) -> Agent {
        let mut child = Command::new(env!("CARGO_BIN_EXE_dactile-mcp"))
            .args(args)
            .env("HOME", home)
            .env("DACTILE_CONFIG", home.join("config.toml"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_STATE_HOME", home.join("state"))
            .env("XDG_CACHE_HOME", home.join("cache"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let to = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        Agent { child, to, from }
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        writeln!(
            self.to,
            "{}",
            json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params })
        )
        .unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    /// What a tool said, and whether it failed.
    fn call(&mut self, name: &str, args: Value) -> (String, bool) {
        let r = self.ask("tools/call", json!({ "name": name, "arguments": args }));
        let r = &r["result"];
        let text = r["content"][0]["text"].as_str().unwrap().to_string();
        (text, r["isError"].as_bool().unwrap())
    }

    fn done(self, name: &str, args: Value) -> (String, Agent) {
        let mut me = self;
        let (text, failed) = me.call(name, args);
        assert!(!failed, "{name}: {text}");
        (text, me)
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn home(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dactile-mcp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("plays")).unwrap();
    let plays = dir.join("plays");
    std::fs::write(
        dir.join("config.toml"),
        format!("plays_dir = {:?}\n", plays.display().to_string()),
    )
    .unwrap();
    dir
}

const PLAY: &str = "Kar Masalı\nYazan: Örnek Yazar\n\nKişiler:\nADA — Köy öğretmeni\nBARAN\n\n# Kar Yağarken\n\n## Değirmen — Akşam\n\n(Dışarıda kar.)\n\nADA: Kapıyı kim açık bıraktı?\n\nBARAN: Rüzgâr açtı, kar getirdi.\n";

#[test]
fn an_agent_reads_notes_and_writes() {
    let home = home("writes");
    let mut a = Agent::new(&home, &[]);
    let hello = a.ask("initialize", json!({ "protocolVersion": "2025-06-18" }));
    assert_eq!(hello["result"]["serverInfo"]["name"], "dactile");
    writeln!(
        a.to,
        "{}",
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
    )
    .unwrap();
    assert_eq!(
        a.ask("tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        7
    );

    let (_, a) = a.done("create_play", json!({ "text": PLAY }));
    let path = home.join("plays/kar-masali/kar-masali.tex");
    let (said, a) = a.done("list_plays", json!({}));
    assert!(
        said.starts_with(
            "Kar Masalı [kar-masali.tex] — Örnek Yazar; 1 acts, 1 scenes, 2 characters"
        ),
        "{said}"
    );
    let (said, a) = a.done("read_play", json!({ "play": "kar masalı" }));
    assert!(
        said.contains("BARAN: Rüzgâr açtı, kar getirdi.") && !said.contains('\\'),
        "{said}"
    );

    let about = json!({ "play": "kar-masali", "about": "kim açık bıraktı", "note": "Çok erken mi soruyor?" });
    let (_, a) = a.done("add_note", about);
    let (listed, mut a) = a.done("list_notes", json!({ "play": "kar-masali" }));
    let line = said
        .lines()
        .find(|l| l.contains("kim açık"))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    assert!(
        listed.contains(&format!(
            "[open] line {line}, Claude: “kim açık bıraktı” — Çok"
        )),
        "{listed}\n{said}"
    );
    assert!(
        a.call(
            "add_note",
            json!({ "play": "kar-masali", "about": "hiç yok", "note": "?" })
        )
        .1
    );

    let change = json!({ "play": "kar-masali", "old": "kar getirdi.", "new": "karı getirdi." });
    let before = std::fs::read_to_string(&path).unwrap();
    // Open in another Dactile (a second server stands in for it): not touched.
    let other = Agent::new(&home, &[]);
    let host = std::fs::read_to_string("/etc/hostname").unwrap_or_default();
    let held = dactile::file::lock_path(&path);
    std::fs::write(&held, format!("{} {} now\n", other.child.id(), host.trim())).unwrap();
    assert!(a.call("edit_play", change.clone()).1);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    drop(other);
    let (_, mut a) = a.done("edit_play", change);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        before.replace("kar getirdi.", "karı getirdi.")
    );

    // Out of the plays there is nothing.
    assert!(a.call("read_play", json!({ "play": "../config.toml" })).1);
    assert!(
        a.call("read_play", json!({ "play": home.join("config.toml") }))
            .1
    );
    drop(a);
    std::fs::remove_dir_all(&home).unwrap();
}

#[test]
fn one_that_only_reads_writes_nothing() {
    let home = home("reads");
    let mut a = Agent::new(&home, &["--read-only"]);
    assert_eq!(
        a.ask("tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert!(a.call("create_play", json!({ "text": PLAY })).1);
    assert_eq!(std::fs::read_dir(home.join("plays")).unwrap().count(), 0);
    drop(a);
    std::fs::remove_dir_all(&home).unwrap();
}
