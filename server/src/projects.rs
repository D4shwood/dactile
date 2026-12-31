//! Projects: plays several people share. Everyone keeps their own plays in
//! their own folder; a project's plays are in the project's, and its
//! members reach them by the role they have there.
//!
//! - `gate/projects.json`: every project, its members and their roles, and
//!   how its plays are written: in turns, or together. Backed up.
//! - `projects/<id>/plays/`: its plays. Backed up.
//!
//! The gate tells each person's server which of these folders it may write
//! in and which it may only read (`Reach`), when it starts it; when that
//! changes, the server is started again.

use crate::people;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Writes, and says who is in and how the plays are written.
    Admin,
    Writer,
    /// Reads the plays and their PDFs, and leaves notes; changes no play.
    Reader,
    /// Reads, and nothing else.
    Viewer,
}

impl Role {
    pub fn writes(self) -> bool {
        matches!(self, Role::Admin | Role::Writer)
    }

    pub fn notes(self) -> bool {
        self != Role::Viewer
    }

    /// How much it may do, to compare two.
    fn rank(self) -> u8 {
        match self {
            Role::Viewer => 0,
            Role::Reader => 1,
            Role::Writer => 2,
            Role::Admin => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// One writes a play at a time; whoever opens it next reads until they
    /// are done.
    #[default]
    Turns,
    /// Several write the same play at once.
    Together,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    /// Its folder's name, `kar-masali-provasi`. It never changes.
    pub id: String,
    pub name: String,
    pub members: BTreeMap<String, Role>,
    #[serde(default)]
    pub mode: Mode,
    /// One play someone shared (`share.rs`), not a project they started: it
    /// shows as a play.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub single: bool,
}

/// A project's folder, as a person's server is told it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    pub id: String,
    pub name: String,
    /// Its plays' folder.
    pub dir: PathBuf,
    pub role: Role,
    pub mode: Mode,
    #[serde(default)]
    pub single: bool,
}

impl Reach {
    /// Whether they may put a play of it in the archive, and bring it back.
    pub fn archives(&self) -> bool {
        self.role == Role::Admin || (!self.single && self.role.writes())
    }
}

fn file(home: &Path) -> PathBuf {
    home.join("gate/projects.json")
}

pub fn folder(home: &Path, id: &str) -> PathBuf {
    home.join("projects").join(id).join("plays")
}

/// Makes the project's folder, marked as shared: its plays' history is
/// kept in it (`dactile::file::history_dir`), not by whoever saved them.
pub fn prepare(home: &Path, id: &str) -> std::io::Result<PathBuf> {
    let plays = folder(home, id);
    std::fs::create_dir_all(&plays)?;
    let mark = home
        .join("projects")
        .join(id)
        .join(dactile::file::SHARED_MARK);
    if !mark.exists() {
        std::fs::write(mark, "")?;
    }
    Ok(plays)
}

fn lang(tr: &str, en: &str) -> String {
    dactile::lang::f(tr, en, &[])
}

pub fn list(home: &Path) -> Vec<Project> {
    std::fs::read_to_string(file(home))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<Project>>(&t).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| people::valid_id(&p.id))
        .collect()
}

fn keep(home: &Path, all: &[Project]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(all).map_err(|e| e.to_string())?;
    people::write(&file(home), &text, false).map_err(|e| e.to_string())
}

/// Held from reading the list to keeping it changed: of two changes at
/// once, the second would be made to the list as it was before the first.
fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn find(home: &Path, id: &str) -> Option<Project> {
    list(home).into_iter().find(|p| p.id == id)
}

/// The projects `who` is in, with their role in each.
pub fn of(home: &Path, who: &str) -> Vec<(Project, Role)> {
    list(home)
        .into_iter()
        .filter_map(|p| {
            let role = *p.members.get(who)?;
            Some((p, role))
        })
        .collect()
}

/// The folders `who`'s server may reach, theirs aside.
pub fn reach(home: &Path, who: &str) -> Vec<Reach> {
    of(home, who)
        .into_iter()
        .map(|(p, role)| Reach {
            dir: prepare(home, &p.id).unwrap_or_else(|_| folder(home, &p.id)),
            id: p.id,
            name: p.name,
            role,
            mode: p.mode,
            single: p.single,
        })
        .collect()
}

/// A folder's name from a project's: `Kar Masalı Provası` →
/// `kar-masali-provasi`.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        let c = match c {
            'ç' => 'c',
            'ğ' => 'g',
            'ı' | 'i' | 'î' => 'i',
            'ö' => 'o',
            'ş' => 's',
            'ü' | 'û' => 'u',
            'â' => 'a',
            c => c,
        };
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out: String = out.trim_end_matches('-').chars().take(28).collect();
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "proje".into() } else { out }
}

fn clean(name: &str) -> Result<String, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = name.chars().filter(|c| !c.is_control()).take(80).collect();
    if name.is_empty() {
        return Err(lang("Projenin bir adı olmalı.", "A project needs a name."));
    }
    Ok(name)
}

/// A new project, with `by` its admin.
pub fn create(home: &Path, name: &str, by: &str) -> Result<Project, String> {
    let p = blank(home, name, by)?;
    add(home, p.clone())?;
    Ok(p)
}

/// The project kept on the list.
pub fn add(home: &Path, p: Project) -> Result<(), String> {
    let _one = one_at_a_time();
    let mut all = list(home);
    all.push(p);
    keep(home, &all)
}

/// Projects one person may be the admin of, plays they shared by themselves
/// among them. No one comes near it writing plays: it is there for a script.
/// How much is in them is counted with the rest of their space (`lib.rs`).
pub const MOST: usize = 200;

/// A project with its folder made, not on the list yet.
pub fn blank(home: &Path, name: &str, by: &str) -> Result<Project, String> {
    let name = clean(name)?;
    let all = list(home);
    let theirs = |p: &&Project| p.members.get(by) == Some(&Role::Admin);
    if all.iter().filter(theirs).count() >= MOST {
        return Err(lang(
            "Çok fazla ortak oyunun ve projen var: yenisinden önce birini sil ya da birinden ayrıl.",
            "You have too many shared plays and projects: erase or leave one before another.",
        ));
    }
    let base = slug(&name);
    let mut id = base.clone();
    let mut n = 2;
    while all.iter().any(|p| p.id == id) || home.join("projects").join(&id).exists() {
        id = format!("{base}-{n}");
        n += 1;
    }
    prepare(home, &id).map_err(|e| e.to_string())?;
    Ok(Project {
        id,
        name,
        members: BTreeMap::from([(by.to_string(), Role::Admin)]),
        mode: Mode::Turns,
        single: false,
    })
}

/// Plays shared by themselves and then erased, of which `who` was the
/// owner: nothing is left of them, who they were shared with included.
/// Which ones.
pub fn sweep(home: &Path, who: &str) -> Result<Vec<Project>, String> {
    let _one = one_at_a_time();
    let mut all = list(home);
    let (gone, stay): (Vec<Project>, Vec<Project>) = all.drain(..).partition(|p| {
        p.single && p.members.get(who) == Some(&Role::Admin) && !has_play(&folder(home, &p.id), 3)
    });
    if gone.is_empty() {
        return Ok(gone);
    }
    keep(home, &stay)?;
    for p in &gone {
        // The copy kept as it was first shared is in it.
        std::fs::remove_dir_all(home.join("projects").join(&p.id)).map_err(|e| e.to_string())?;
    }
    Ok(gone)
}

/// A play anywhere in `dir`, its archive too. What can't be read counts as
/// one: only an empty place is swept.
fn has_play(dir: &Path, deep: usize) -> bool {
    let Ok(all) = std::fs::read_dir(dir) else {
        return dir.exists();
    };
    all.into_iter().any(|e| {
        e.map_or(true, |e| {
            let p = e.path();
            if p.is_dir() {
                deep == 0 || has_play(&p, deep - 1)
            } else {
                dactile::library::is_play_file(&p)
            }
        })
    })
}

/// Changes project `id` with `change`, if `by` is its admin.
fn change(
    home: &Path,
    id: &str,
    by: &str,
    change: impl FnOnce(&mut Project) -> Result<(), String>,
) -> Result<Project, String> {
    let _one = one_at_a_time();
    let mut all = list(home);
    let Some(p) = all.iter_mut().find(|p| p.id == id) else {
        return Err(lang("Böyle bir proje yok.", "There is no such project."));
    };
    if p.members.get(by) != Some(&Role::Admin) {
        return Err(lang(
            "Bunu yalnızca projenin yöneticisi yapabilir.",
            "Only the project's admin can do that.",
        ));
    }
    change(p)?;
    let p = p.clone();
    keep(home, &all)?;
    Ok(p)
}

fn one_admin_left(p: &Project) -> Result<(), String> {
    if p.members.values().any(|r| *r == Role::Admin) {
        Ok(())
    } else {
        Err(lang(
            "Projede en az bir yönetici kalmalı.",
            "A project needs an admin.",
        ))
    }
}

/// Puts `who` in the project with `role`, or takes them out with `None`.
/// Only someone the site knows can be put in.
pub fn set_member(
    home: &Path,
    id: &str,
    by: &str,
    who: &str,
    role: Option<Role>,
) -> Result<Project, String> {
    if role.is_some() && people::find(home, who).is_none() {
        return Err(lang(
            "Bu kişinin sitede hesabı yok.",
            "This person has no account here.",
        ));
    }
    // A shared play's writers put people in too: someone new, with no more
    // than they have themselves. The rest is the admin's.
    if let Some(r) = role
        && let Some(p) = find(home, id)
        && p.single
        && p.members.get(by) == Some(&Role::Writer)
        && !p.members.contains_key(who)
        && r != Role::Admin
    {
        return let_in(home, id, who, r);
    }
    change(home, id, by, |p| {
        match role {
            Some(r) => {
                p.members.insert(who.to_string(), r);
            }
            None => {
                p.members.remove(who);
            }
        }
        one_admin_left(p)
    })
}

/// `who` comes into the project with `role`: put in by a writer, or by a
/// link its admin opened. One who may do more already keeps that.
pub fn let_in(home: &Path, id: &str, who: &str, role: Role) -> Result<Project, String> {
    let _one = one_at_a_time();
    let mut all = list(home);
    let Some(p) = all.iter_mut().find(|p| p.id == id) else {
        return Err(lang("Böyle bir proje yok.", "There is no such project."));
    };
    let has = p.members.entry(who.to_string()).or_insert(role);
    if has.rank() < role.rank() {
        *has = role;
    }
    let p = p.clone();
    keep(home, &all)?;
    Ok(p)
}

/// Who someone means by what they typed: a user name in full, or an address
/// known to be its owner's. An address nobody checked could be anyone's
/// typing, and would let them into a play meant for another.
pub fn someone(home: &Path, typed: &str) -> Option<people::Person> {
    let p = people::find_by_either(home, typed)?;
    (!typed.contains('@') || p.checked).then_some(p)
}

/// Those `who` shares a project with, themselves aside.
pub fn known_to(home: &Path, who: &str) -> std::collections::BTreeSet<String> {
    let mut out: std::collections::BTreeSet<String> = of(home, who)
        .into_iter()
        .flat_map(|(p, _)| p.members.into_keys())
        .collect();
    out.remove(who);
    out
}

pub fn set_mode(home: &Path, id: &str, by: &str, mode: Mode) -> Result<Project, String> {
    change(home, id, by, |p| {
        p.mode = mode;
        Ok(())
    })
}

pub fn rename(home: &Path, id: &str, by: &str, name: &str) -> Result<Project, String> {
    let name = clean(name)?;
    change(home, id, by, |p| {
        p.name = name;
        Ok(())
    })
}

/// `who` leaves the project; the last admin can't.
pub fn leave(home: &Path, id: &str, who: &str) -> Result<Project, String> {
    let _one = one_at_a_time();
    let mut all = list(home);
    let Some(p) = all
        .iter_mut()
        .find(|p| p.id == id && p.members.contains_key(who))
    else {
        return Err(lang("Bu projede değilsin.", "You aren't in this project."));
    };
    p.members.remove(who);
    one_admin_left(p)?;
    let p = p.clone();
    keep(home, &all)?;
    Ok(p)
}

/// `who` out of every project, and the projects in `go` off the list. One
/// left with no admin gets the first of those who write in it as its admin.
pub fn without(home: &Path, who: &str, go: &[Project]) -> Result<(), String> {
    let _one = one_at_a_time();
    let mut all = list(home);
    all.retain(|p| !go.iter().any(|g| g.id == p.id));
    for p in &mut all {
        if p.members.remove(who).is_some()
            && !p.members.values().any(|r| *r == Role::Admin)
            && let Some(r) = p.members.values_mut().find(|r| r.writes())
        {
            *r = Role::Admin;
        }
    }
    keep(home, &all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("dactile-projects-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        people::add(&d, "ada", "Ada", true, None).unwrap();
        people::add(&d, "baran", "Baran", false, None).unwrap();
        people::add(&d, "cem", "Cem", false, None).unwrap();
        d
    }

    #[test]
    fn names_become_folders() {
        assert_eq!(slug("Kar Masalı Provası"), "kar-masali-provasi");
        assert_eq!(slug("  Şölen / Ünlü! "), "solen-unlu");
        assert_eq!(slug("…"), "proje");
    }

    #[test]
    fn changes_at_once_are_all_kept_and_no_one_starts_projects_without_end() {
        let h = home("many");
        std::thread::scope(|s| {
            for n in 0..8 {
                let h = &h;
                s.spawn(move || {
                    for k in 0..5 {
                        let id = format!("p-{n}-{k}");
                        add(
                            h,
                            Project {
                                id: id.clone(),
                                name: id,
                                members: BTreeMap::from([("ada".into(), Role::Admin)]),
                                mode: Mode::Turns,
                                single: false,
                            },
                        )
                        .unwrap();
                    }
                });
            }
        });
        assert_eq!(list(&h).len(), 40);
        let mut all = list(&h);
        for n in 40..MOST {
            all.push(Project {
                id: format!("q-{n}"),
                ..all[0].clone()
            });
        }
        keep(&h, &all).unwrap();
        assert!(create(&h, "Bir Tane Daha", "ada").is_err());
        assert!(!h.join("projects/bir-tane-daha").exists());
        // Another's are not theirs.
        assert!(create(&h, "Kar Masalı", "baran").is_ok());
        std::fs::remove_dir_all(h).unwrap();
    }

    #[test]
    fn the_admin_says_who_is_in_and_one_always_stays() {
        let h = home("roles");
        let p = create(&h, "Kar Masalı", "ada").unwrap();
        assert!(folder(&h, &p.id).is_dir());
        // A second of the same name gets a folder of its own.
        assert_eq!(
            create(&h, "Kar Masalı", "baran").unwrap().id,
            "kar-masali-2"
        );

        set_member(&h, &p.id, "ada", "baran", Some(Role::Writer)).unwrap();
        set_member(&h, &p.id, "ada", "cem", Some(Role::Reader)).unwrap();
        // Only the admin, and only people the site knows.
        assert!(set_member(&h, &p.id, "baran", "cem", Some(Role::Writer)).is_err());
        assert!(set_member(&h, &p.id, "ada", "yok", Some(Role::Writer)).is_err());
        assert!(set_mode(&h, &p.id, "cem", Mode::Together).is_err());
        assert_eq!(
            set_mode(&h, &p.id, "ada", Mode::Together).unwrap().mode,
            Mode::Together
        );

        let cem = reach(&h, "cem");
        assert_eq!(cem.len(), 1);
        assert_eq!(
            (cem[0].role, cem[0].dir.clone()),
            (Role::Reader, folder(&h, &p.id))
        );
        assert_eq!(reach(&h, "baran").len(), 2);

        // The last admin can't go, nor be made something else.
        assert!(leave(&h, &p.id, "ada").is_err());
        assert!(set_member(&h, &p.id, "ada", "ada", Some(Role::Writer)).is_err());
        leave(&h, &p.id, "cem").unwrap();
        assert!(reach(&h, "cem").is_empty());

        // Ada off the site: who writes in the project keeps it.
        without(&h, "ada", &[]).unwrap();
        assert_eq!(
            find(&h, &p.id).unwrap().members.get("baran"),
            Some(&Role::Admin)
        );
        std::fs::remove_dir_all(h).unwrap();
    }
}
