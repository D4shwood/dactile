//! The play's details and the look of its cover and cast page, in one form.

use crate::people::{Made, diff};
use dactile::dakt::{self, Look};
use dactile::info::{self, PartLook, Side};
use dactile::{lang, tex};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
pub struct Part {
    /// `coverstyle` or `caststyle`.
    pub command: String,
    pub part: String,
    pub look: PartLook,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct CoverForm {
    /// By command: `title`, `author` and the rest.
    pub fields: BTreeMap<String, String>,
    pub final_copy: bool,
    pub side: String,
    pub own_page: bool,
    pub latin: bool,
    pub contents: bool,
    pub parts: Vec<Part>,
}

pub fn read(text: &str) -> CoverForm {
    let parts = |command: &str, list: &[(&str, &str)]| -> Vec<Part> {
        list.iter()
            .map(|(part, _)| Part {
                command: command.to_string(),
                part: part.to_string(),
                look: info::part_look(text, command, part),
            })
            .collect()
    };
    let mut all = parts("coverstyle", &info::COVER_PARTS);
    all.extend(parts("caststyle", &info::CAST_PARTS));
    CoverForm {
        fields: info::FIELDS
            .iter()
            .map(|(cmd, _)| {
                let v = info::get(text, cmd).unwrap_or_default();
                (cmd.to_string(), tex::unescape_text(&v))
            })
            .collect(),
        final_copy: info::is_final(text),
        side: info::scene_align(text).word().to_string(),
        own_page: info::cast_own_page(text),
        latin: info::latin_cast(text),
        contents: info::contents_page(text),
        parts: all,
    }
}

fn updated(text: &str, form: &CoverForm) -> String {
    let mut new = text.to_string();
    let mut put = |edit: &dyn Fn(&str) -> Option<tex::Edit>| {
        if let Some(e) = edit(&new) {
            new = tex::apply(&new, &[e]);
        }
    };
    for (cmd, value) in &form.fields {
        let value = tex::escape_text(value.trim());
        put(&|t| info::fill(t, cmd, &value));
    }
    // A play with neither option is a draft, and stays without one.
    put(&|t| {
        (info::is_final(t) != form.final_copy)
            .then(|| info::set_final(t, form.final_copy))
            .flatten()
    });
    let side = Side::parse(&form.side).unwrap_or(Side::Center);
    put(&|t| info::set_scene_align(t, side));
    put(&|t| info::set_cast_own_page(t, form.own_page));
    put(&|t| info::set_latin_cast(t, form.latin));
    put(&|t| info::set_contents_page(t, form.contents));
    for p in &form.parts {
        put(&|t| info::set_part_look(t, &p.command, &p.part, &p.look));
    }
    new
}

pub fn write(text: &str, form: &CoverForm) -> Made {
    Made {
        change: diff(text, &updated(text, form)),
        cursor: None,
        message: lang::l("Oyun bilgisi güncellendi.", "Cover details updated.").to_string(),
    }
}

/// A `.dakt` play's form: what the cover says is in the text, how it looks is
/// kept beside it.
pub fn read_dakt(text: &str, look: &Look) -> CoverForm {
    let parts = |command: &str, list: &[(&str, &str)], looks: &BTreeMap<String, PartLook>| {
        list.iter()
            .map(|(part, _)| Part {
                command: command.to_string(),
                part: part.to_string(),
                look: looks.get(*part).cloned().unwrap_or_default(),
            })
            .collect::<Vec<_>>()
    };
    let mut all = parts("coverstyle", &info::COVER_PARTS, &look.cover);
    all.extend(parts("caststyle", &info::CAST_PARTS, &look.cast));
    CoverForm {
        fields: info::FIELDS
            .iter()
            .map(|(name, _)| (name.to_string(), dakt::get_field(text, name)))
            .collect(),
        final_copy: look.clean,
        side: Side::parse(&look.scene_align)
            .unwrap_or(Side::Center)
            .word()
            .to_string(),
        own_page: !look.cast_runs_on,
        latin: look.latin_cast,
        contents: look.contents,
        parts: all,
    }
}

/// The form into `look`, and what it changes in the text.
pub fn write_dakt(text: &str, form: &CoverForm, look: &mut Look) -> Made {
    let mut new = text.to_string();
    // In the cover's own order, not the alphabet's.
    for (name, _) in info::FIELDS {
        if let Some(value) = form.fields.get(name)
            && value.trim() != dakt::get_field(&new, name)
        {
            new = dakt::set_field(&new, name, value);
        }
    }
    look.clean = form.final_copy;
    look.scene_align = match Side::parse(&form.side) {
        None | Some(Side::Center) => String::new(),
        Some(side) => side.word().to_string(),
    };
    look.cast_runs_on = !form.own_page;
    look.latin_cast = form.latin;
    look.contents = form.contents;
    for p in &form.parts {
        let looks = match p.command.as_str() {
            "coverstyle" => &mut look.cover,
            "caststyle" => &mut look.cast,
            _ => continue,
        };
        if p.look == PartLook::default() {
            looks.remove(&p.part);
        } else {
            looks.insert(p.part.clone(), p.look.clone());
        }
    }
    Made {
        change: diff(text, &new),
        cursor: None,
        message: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_play_keeps_its_words_in_the_text_and_its_look_beside_it() {
        let play = "Kar\nYazan: Ada *Yıldız*\n\nKişiler:\nADA\n\n# \n## Köy\nADA: Kar.\n";
        let mut look = Look::default();
        let mut f = read_dakt(play, &look);
        assert_eq!(f.fields["author"], "Ada Yıldız");
        let same = write_dakt(play, &f, &mut look);
        assert_eq!(same.change.from, same.change.to);
        assert_eq!((same.change.insert.as_str(), &look), ("", &Look::default()));
        f.fields.insert("editedby".into(), "Baran".into());
        f.side = "left".into();
        f.own_page = false;
        f.contents = true;
        f.parts[0].look.align = "left".into();
        write_dakt(play, &f, &mut look);
        let mut g = read_dakt(play, &look);
        g.fields = f.fields.clone();
        assert_eq!(format!("{f:?}"), format!("{g:?}"));
        let tex = dakt::to_tex(&dakt::set_field(play, "editedby", "Baran"), &look).text;
        for line in [
            "\\editedby{Baran}",
            "\\coverstyle{title}{align=left}",
            "\\scenetitleflush[left]",
            "\\kisiler*",
        ] {
            assert!(tex.contains(line), "{line}: {tex}");
        }
    }

    const PLAY: &str = "\\documentclass{tiyatro}\n\\title{Kar}\n\\author{Örnek Yazar}\n\\editedby{}\n\\draft{0.1}\n\\address{}\n\\begin{document}\n\\maketitle\n\\kisiler\n\n#sahne Kıyı\n\\end{document}\n";

    #[test]
    fn the_form_changes_only_what_was_changed() {
        assert_eq!(updated(PLAY, &read(PLAY)), PLAY);
        let mut f = read(PLAY);
        f.fields.insert("editedby".into(), "Örnek Kolektif".into());
        f.own_page = false;
        f.latin = true;
        f.side = "left".into();
        f.parts[0].look.align = "left".into();
        let out = updated(PLAY, &f);
        assert!(out.contains("\\editedby{Örnek Kolektif}\n"));
        assert!(out.contains("\\kisiler*\n") && out.contains("\\dramatispersonae\n"));
        assert!(out.contains("\\scenetitleflush[left]\n"));
        assert!(out.contains("\\coverstyle{title}{align=left}\n"));
        assert!(out.contains("\\address{}\n"));
    }
}
