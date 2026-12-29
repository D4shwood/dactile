//! Dactile — Dynamic Stagewright.
//!
//! The play model: a `.tex` file written for the tiyatro class, read and
//! written back byte for byte. The terminal interface lives in the binary.

pub mod archive;
pub mod book;
pub mod buffer;
pub mod build;
pub mod cast;
pub mod casting;
pub mod check;
pub mod complete;
pub mod config;
pub mod dakt;
pub mod file;
pub mod guide;
pub mod import;
pub mod info;
pub mod keys;
pub mod lang;
pub mod lex;
pub mod library;
pub mod memorize;
pub mod merge;
pub mod notes;
pub mod outline;
pub mod outputs;
pub mod render;
pub mod shelf;
pub mod sidecar;
pub mod site;
pub mod source;
pub mod spell;
pub mod stage;
pub mod structure;
pub mod sync;
pub mod synctex;
pub mod templates;
pub mod tex;
pub mod timing;
pub mod typst;
pub mod word;
pub mod writing;

/// The tiyatro class files, carried inside the app so a play needs nothing
/// installed besides XeLaTeX.
pub mod class {
    pub const CLS: &str = include_str!("../../tex/tiyatro.cls");
    pub const CORE: &str = include_str!("../../tex/tiyatro-core.sty");
    pub const THEME: &str = include_str!("../../tex/tiyatro-theme.sty");

    /// The files by name, ready to be written next to a play or into a
    /// TEXINPUTS folder.
    pub const FILES: [(&str, &str); 3] = [
        ("tiyatro.cls", CLS),
        ("tiyatro-core.sty", CORE),
        ("tiyatro-theme.sty", THEME),
    ];

    /// "1.0.0", from the class's `\ProvidesClass` line.
    pub fn version() -> &'static str {
        CLS.lines()
            .find(|l| l.starts_with("\\ProvidesClass"))
            .and_then(|l| l.split(" v").nth(1))
            .and_then(|rest| rest.split_whitespace().next())
            .unwrap_or("?")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn class_version() {
        assert_eq!(super::class::version(), "1.14.0");
    }
}
