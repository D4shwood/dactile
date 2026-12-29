# Dactile

Stage play writer for the tiyatro XeLaTeX class. Rust workspace: `core` (crate `dactile`), `backend` (the desktop's commands without Tauri), `app/src-tauri` + `app/src` (Dactile, the desktop app: Tauri 2, Svelte 5, CodeMirror 6; the window calls the backend through one `call` command). The class is in `tex/`. What the Rust side sends the screen is typed once, in Rust: such a struct derives `ts_rs::TS` (`#[ts(export)]` for the ones `app/src/lib/api.ts` names), and `cargo test` writes `app/src/lib/bindings/`, which is never edited by hand; CI fails when it is out of date. `tui/` is Dactile Light, the terminal app, retired at 0.3.0-beta.2: outside the workspace, not built or changed.

The file format is changing before 2.0: `core/src/dakt/` reads the new `.dakt` play, where what is on the page is what is in the file and no macro is (its rules are at the top of `mod.rs`), turns an old `.tex` play into it (`from_tex`) and prints it by way of the class's TeX (`to_tex`). The file itself is a zip (`pack.rs`) with the play's text, its notes, its corkboard and how it is printed, so one file is the whole play. New plays are `.dakt` (`backend/src/page.rs` reads the page, `app/src/lib/dakt.ts` and `dakt.css` are its editor, `core/src/dakt/disk.rs` its file); old ones stay `.tex`, with `editor.ts`, until their writer says yes to the question asked as they open (`library::convert`): the new play stands for the `.tex` beside it, which is not touched. What only reads TeX (who plays whom, memorizing, Word, copies with notes) is given the play as TeX with the way back (`page::as_tex`, `page::Names`); what changes the text has its own way (`backend/src/roll.rs`: people, a scene split or joined; `page::units`: moving scenes). What `.dakt` can't do yet is `LATER` in `Writer.svelte`.

The desktop's F5 PDF is Typst's: `core/src/typst.rs` writes a play as Typst source in the class's look (`core/src/typst/tiyatro.typ`) and remembers which line each word came from, and `app/src-tauri/src/typeset.rs` sets it with the Typst crates built into the desktop and tells the window where the lines are on the pages (`app/src/lib/pdf/places.ts`). Actors' copies, copies with notes, the scene table and the book are Typst's there too (`typst::copy`, `with_notes`, `table`, `book`; `typst::aside` calls what the desktop gave it in `set_by`). TeX that Typst has no word for sends the build to XeLaTeX, where there is one. The server and the browser are XeLaTeX's alone. A change to the class's look is made in both. The window shows the play in Century Schoolbook (`app/src-tauri/fonts/`), from the cache; the PDF beside the play, which is printed and sent, is in Times and takes fewer pages. A play with a `\playfont` of its own is one PDF.

Dactile Web is here too, and its plan is `docs/web.md`. `server/`: `dactile-server`, the backend's commands over HTTP for one person, paths kept inside their folder (`confine.rs`); and `dactile-gate` (`gate.rs`), which signs people in (accounts by invitation, `people.rs`; mail, `mail.rs`; shared projects and their roles, `projects.rs`; a project's plays written live in their rooms, `room.rs`, with `app/src/lib/live.ts` on the page; one play shared, `share.rs`, and its link, `links.rs`, whose own page is `app/web/link/`) and gives each a `dactile-server` of their own, in a box of its own (`boxed.rs`). `app/web/door/` is its sign-in page. `app/web/`: the browser's way in to the same interface (`app/src`), where `app/web/shim/` stands in for `@tauri-apps/api`; anything `app/src` takes from Tauri needs its shim. `web-wasm/` (`dactile-wasm`): the backend's text-only commands (`TEXT_ONLY` in `backend/src/commands.rs`) built for the browser, which runs them itself and sends the rest to the server; and for the page, in the desktop's window too: `app/src/lib/reader.ts` reads the play there as each letter is typed, in the same frame, so nothing shows as a macro first; so `core` and `backend` must keep compiling for `wasm32-unknown-unknown`. `app/web/wasm.sh` builds it (the window's scripts and the web's run it first) and needs `wasm-bindgen` of `Cargo.lock`'s version, on the PATH or in `target/tools`. `deploy/`: putting the server up, on two sites: the trial one (`deploy.sh pbe`) first, then the real one (`deploy.sh live`), which takes only what the trial one runs; `deploy/yedek/`: the backup that leaves the machine, closed, and the way back from it.

A play is not deleted but archived (`core/src/archive.rs`): `.arsiv/` in the plays' folder, with its history and a note of where it was; from there it comes back or is erased for good.

`mcp/`: `dactile-mcp`, the plays for an AI agent over the Model Context Protocol, on stdin and stdout: reads, notes, changes (a version kept first, none while the play is open), new plays, PDFs. `--read-only` writes nothing.

Checks: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `cargo build -p dactile-wasm --target wasm32-unknown-unknown`, `npm run check`, `npm run check:web`, `npm test` (the themes' contrast) and `npm run e2e` in `app/`, `tex/test/run.sh`. Ports: desktop dev 1420, web dev 1421 (passes `/api` on), server 1430.

`npm run e2e` (`app/e2e/`, Playwright; `npx playwright install chromium` once) opens the built interface in a real browser against a gate of its own, in a temporary folder: saving, writing (keys, menu, clipboard, notes), a project's play live on two pages, the exports. `@codemirror/view` is held at 6.44.3: 6.44.4 freezes the page when the play's last line is typed in.

Run the web locally: `DACTILE_DATA=<scratch> DACTILE_PASSWORD=<12+ chars> cargo run -p dactile-server`, and `npm run dev:web` in `app/`.

## Working

One session does the work, directly on `main`. Agents in `.claude/agents/` are there if a job really needs one; none run by default, and two only one after the other. This is a small project on a small machine: no team reports, no worktrees.

- Tests and clippy pass, the code that writes files gets a look, the user judges how it looks.
- One compile at a time: `flock ~/.cache/dactile-team/build.lock cargo ...`.

## Rules

- Tests never touch real user settings or files: `.cargo/config.toml` points `cargo test` and `cargo run` into `target`, and `core/tests/settings_stay_out.rs` checks it. A binary run directly needs `DACTILE_CONFIG` and `XDG_CONFIG_HOME` set to a temporary place.
- This repository is public: fictional names only in code, tests, comments and commits. Book text never enters it. Check the diff before each commit.
- Never take screenshots of the user's screen. Test in headless Weston or a browser pane.
- Kill test processes by explicit PID after listing them. No `pkill`.
- Don't push, tag, release or put the server up without the user's yes for that action.
- Commit with `git -c user.email=D4shwood@users.noreply.github.com commit` and end with the `Co-Authored-By` line.
- The cursor always blinks.
- The user runs sudo themselves. Reply to the user in Turkish, using they/them.
