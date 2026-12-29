//! One site's people and plays moved into another's.

use dactile::{archive, dakt, file, library};
use dactile_server::projects::Role;
use dactile_server::{links, move_in::move_in, people, projects};
use std::fs;
use std::path::{Path, PathBuf};

fn play(at: &Path, title: &str) {
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    dakt::disk::change(at, |p| {
        p.text = format!("{title}\n\nKişiler:\nADA\n\n## Köy\n\nADA: Kar.\n");
        Ok(())
    })
    .unwrap();
}

/// What is in a folder: every file, and what it holds.
fn all(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().is_dir() {
            out.extend(all(&e.path()));
        } else {
            out.push((e.path(), fs::read(e.path()).unwrap()));
        }
    }
    out.sort();
    out
}

#[test]
fn everyone_comes_with_their_plays_and_their_earlier_versions() {
    let root = std::env::temp_dir().join(format!("dactile-move-in-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let (old, new) = (root.join("deneme"), root.join("asil"));
    fs::create_dir_all(&old).unwrap();
    fs::create_dir_all(&new).unwrap();
    let (old, new) = (old.canonicalize().unwrap(), new.canonicalize().unwrap());

    people::add(&old, "ada", "Ada", true, Some("ada@example.com")).unwrap();
    people::add(&old, "baran", "Baran", false, None).unwrap();
    people::set_password(&old, "baran", "baranın parolası").unwrap();
    people::key(&old, "baran").unwrap();
    // Ada has an account here already, with nothing in it; Cem is only here.
    people::add(&new, "ada", "Ada Yıldız", true, None).unwrap();
    people::set_password(&new, "ada", "ada'nın yeni parolası").unwrap();
    fs::create_dir_all(new.join("people/ada/plays")).unwrap();
    people::add(&new, "cem", "Cem", false, None).unwrap();

    // A play of Ada's with an earlier version, one in the archive, settings
    // that say where they are; and one shared with Baran, by a link too.
    let ada = old.join("people/ada");
    let kar = ada.join("plays/kar/kar.dakt");
    play(&kar, "Kar");
    let past = file::history_under(&ada.join("share"), &kar);
    file::snapshot(&past, "eski hali", true).unwrap();
    // A play called as the folder of the earlier versions is.
    let named = ada.join("plays/history/history.dakt");
    play(&named, "History");
    let past = file::history_under(&ada.join("share"), &named);
    file::snapshot(&past, "onun eski hali", true).unwrap();
    let gone = ada.join("plays/eski/eski.dakt");
    play(&gone, "Eski");
    archive::keep(&gone, &ada.join("plays")).unwrap();
    fs::create_dir_all(ada.join("config/dactile")).unwrap();
    let settings = |home: &Path| {
        let ada = home.join("people/ada/plays");
        format!(
            "plays_dir = \"{0}\"\nrecent = [\"{0}/kar/kar.dakt\"]\n",
            ada.display()
        )
    };
    fs::write(ada.join("config/dactile/config.toml"), settings(&old)).unwrap();
    fs::create_dir_all(ada.join("cache")).unwrap();
    fs::write(ada.join("cache/x"), "x").unwrap();
    let mut p = projects::create(&old, "Deniz", "ada").unwrap();
    p = projects::set_member(&old, &p.id, "ada", "baran", Some(Role::Writer)).unwrap();
    let deniz = projects::folder(&old, &p.id).join("deniz/deniz.dakt");
    play(&deniz, "Deniz");
    file::snapshot(&file::history_dir(&deniz), "denizin eski hali", true).unwrap();
    let link = links::set(&old, &p, &deniz, Some(Role::Viewer), false, false)
        .unwrap()
        .unwrap();
    let was = all(&old);
    let when = file::modified(&kar);

    // Looked at, nothing changes.
    let here = all(&new);
    let m = move_in(&new, &old, true).unwrap();
    assert_eq!((m.people.len(), m.projects.len(), m.plays), (2, 1, 4));
    assert_eq!(all(&new), here);

    let m = move_in(&new, &old, false).unwrap();
    assert_eq!((m.plays, m.histories, m.left), (4, 3, 0));
    assert_eq!(all(&old), was, "the other site is as it was");

    // The people: Ada as she is here, with the address she had there.
    let ids: Vec<String> = people::list(&new).into_iter().map(|p| p.id).collect();
    assert_eq!(ids, ["ada", "cem", "baran"]);
    let her = people::find(&new, "ada").unwrap();
    assert_eq!(
        (her.name.as_str(), her.mail.as_str()),
        ("Ada Yıldız", "ada@example.com")
    );
    assert!(people::check_password(&new, "ada", "ada'nın yeni parolası").is_some());
    assert!(people::check_password(&new, "baran", "baranın parolası").is_some());
    // The trial's lasting ways in don't come.
    assert!(!new.join("gate/secret/codes.json").exists());

    // The plays, as they were, with what they were before.
    let kar = new.join("people/ada/plays/kar/kar.dakt");
    assert!(library::read(&kar, 100).is_some());
    assert_eq!(file::modified(&kar), when);
    let past = file::history_under(&new.join("people/ada/share"), &kar);
    let text = |dir: &Path| fs::read_to_string(&file::versions(dir)[0]).unwrap();
    assert_eq!(text(&past), "eski hali");
    let named = new.join("people/ada/plays/history/history.dakt");
    let past = file::history_under(&new.join("people/ada/share"), &named);
    assert_eq!(text(&past), "onun eski hali");
    assert_eq!(archive::list(&new.join("people/ada/plays")).len(), 1);
    assert_eq!(
        fs::read_to_string(new.join("people/ada/config/dactile/config.toml")).unwrap(),
        settings(&new)
    );
    assert!(!new.join("people/ada/cache").exists());
    let deniz = projects::folder(&new, &p.id).join("deniz/deniz.dakt");
    assert_eq!(text(&file::history_dir(&deniz)), "denizin eski hali");
    assert_eq!(projects::find(&new, &p.id).unwrap(), p);
    // A link sent before still opens the play.
    assert_eq!(links::find(&new, &link.code).unwrap().2, deniz);
    assert!(!new.join("gelen").exists());

    // Not twice, over what is there now.
    let here = all(&new);
    assert!(move_in(&new, &old, false).is_err());
    assert_eq!(all(&new), here);
    fs::remove_dir_all(&root).unwrap();
}
