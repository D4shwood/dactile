//! Dactile's desktop app: a Svelte front end over `dactile_backend`. The
//! window's commands go through `call` to the backend's table; here are only
//! those a desktop has and a web page doesn't: its file dialogs, its
//! programs, its printer, its screen.

mod site;
mod sync;
mod typeset;

use dactile_backend::{Ctx, Res, err, importing, play};
use std::path::PathBuf;
use tauri::{Manager, State};

type Shared<'a> = State<'a, Ctx>;

/// A command of the backend's, by its name: off the main thread, as some of
/// them run XeLaTeX or read the plays.
#[tauri::command]
async fn call(
    handle: tauri::AppHandle,
    name: String,
    args: serde_json::Value,
) -> Res<serde_json::Value> {
    tauri::async_runtime::spawn_blocking(move || {
        let done = dactile_backend::dispatch(handle.state::<Ctx>().inner(), &name, args);
        if done.is_ok() && sync::writes(&name) {
            handle.state::<sync::Sync>().wake();
        }
        done
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Reads a document (a PDF takes a while) and keeps the draft for the
/// preview; the OCR's progress goes to the window as it comes.
#[tauri::command]
async fn import_read(
    app: Shared<'_>,
    handle: tauri::AppHandle,
    path: String,
    ocr: bool,
) -> Res<importing::Shown> {
    use tauri::Emitter;
    let lang = play::lang_of(&app.lock().cfg);
    let file = PathBuf::from(path);
    let from = file.clone();
    let draft = tauri::async_runtime::spawn_blocking(move || {
        importing::read(&from, lang, ocr, &|done, total| {
            let _ = handle.emit("ocr", (done, total));
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    let shown = importing::shown(&file, &draft);
    app.lock().importing = Some((file, draft));
    Ok(shown)
}

/// The play named on the command line (`dactile oyun.tex`), once.
#[tauri::command]
fn startup(app: Shared) -> Option<String> {
    let mut a = app.lock();
    if a.started {
        return None;
    }
    a.started = true;
    // An AppImage runs from inside itself, and says where it was started.
    let here = std::env::var_os("OWD")
        .map(PathBuf::from)
        .unwrap_or_default();
    std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| dactile::library::is_play_file(p))
        .and_then(|p| dactile::file::real(&here.join(p)).ok())
        .map(|p| p.display().to_string())
}

/// A file's text, for notes from a file.
#[tauri::command]
async fn pick_text() -> Option<String> {
    let f = rfd::AsyncFileDialog::new()
        .add_filter("Metin", &["md", "txt"])
        .pick_file()
        .await?;
    std::fs::read_to_string(f.path()).ok()
}

#[tauri::command]
async fn pick_import() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .add_filter(
            dactile::lang::l("Oyun belgeleri", "Play documents"),
            &dactile::import::EXTENSIONS,
        )
        .pick_file()
        .await
        .map(|f| f.path().display().to_string())
}

/// A file or a folder, in the desktop's own program for it.
#[tauri::command]
fn launch(path: String) -> Res<()> {
    dactile::build::launch(std::path::Path::new(&path)).map_err(err)
}

/// A file selected in the desktop's file manager. It may wait for an answer
/// over D-Bus: off the main thread.
#[tauri::command]
async fn reveal(path: String) -> Res<()> {
    tauri::async_runtime::spawn_blocking(move || {
        dactile::build::reveal(std::path::Path::new(&path)).map_err(err)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn log(message: String) {
    eprintln!("[window] {message}");
}

/// A play picked in the system's file dialog.
#[tauri::command]
async fn pick() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .add_filter("Oyun", &["dakt", "tex"])
        .pick_file()
        .await
        .map(|f| f.path().display().to_string())
}

/// The PDF's bytes, for the preview.
#[tauri::command]
fn pdf(path: String) -> Res<tauri::ipc::Response> {
    std::fs::read(path)
        .map(tauri::ipc::Response::new)
        .map_err(|e| e.to_string())
}

/// The window over the whole screen, for the PDF viewer.
#[tauri::command]
fn full_screen(window: tauri::WebviewWindow, on: bool) -> Res<()> {
    window.set_fullscreen(on).map_err(|e| e.to_string())
}

/// Pages of a PDF to the default printer. `lp` may take a moment: off the
/// main thread.
#[tauri::command]
async fn pdf_print(path: String, first: usize, last: usize, copies: usize) -> Res<()> {
    tauri::async_runtime::spawn_blocking(move || {
        dactile::build::print(std::path::Path::new(&path), first, last, copies).map_err(err)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// A web address from a PDF's link, in the desktop's browser.
#[tauri::command]
fn open_url(url: String) -> Res<()> {
    dactile::build::open_url(&url).map_err(err)
}

/// Who is signed in: on the desktop nobody signs in, and the window shows
/// no way out. The browser's stand-in answers otherwise.
#[tauri::command]
fn door() -> Option<()> {
    None
}

#[tauri::command]
fn sign_out() {}

/// The backend's commands that read only their arguments: with a site's
/// play open they still run here, as the browser runs them itself.
#[tauri::command]
fn text_only() -> &'static [&'static str] {
    dactile_backend::TEXT_ONLY
}

/// Whether this desktop writes plays of its own. `DACTILE_SITE_ONLY` shows,
/// in a debug build, one that opens a site's alone.
#[tauri::command]
fn local_plays() -> bool {
    !(cfg!(debug_assertions) && std::env::var_os("DACTILE_SITE_ONLY").is_some())
}

/// In a debug build with `DACTILE_DEV_EVAL=file`: JavaScript written to that
/// file runs in the window, and the file goes; `!close` alone closes the
/// window as its own button would. For trying the app out from a script,
/// with no hands on it.
fn dev_eval(app: tauri::AppHandle) {
    let Some(path) = std::env::var_os("DACTILE_DEV_EVAL").filter(|_| cfg!(debug_assertions)) else {
        return;
    };
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(300));
            let Ok(js) = std::fs::read_to_string(&path) else {
                continue;
            };
            let _ = std::fs::remove_file(&path);
            if let Some(w) = app.get_webview_window("main") {
                let _ = match js.trim() {
                    "!close" => w.close(),
                    _ => w.eval(js),
                };
            }
        }
    });
}

/// The Turkish dictionary, for a computer that has none (`dict/README.md`).
const WORDS: &[u8] = include_bytes!("../dict/tr_TR.zip");

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Wayland desktops match a window to its menu entry by this name alone:
    // left at the binary's name, the window gets the generic W icon.
    #[cfg(target_os = "linux")]
    glib::set_prgname(Some("io.github.d4shwood.dactile"));
    typeset::offer();
    tauri::Builder::default()
        .manage(Ctx::default())
        .manage(site::Linking::default())
        .manage(sync::Sync::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            dactile_backend::spell::load(app.state::<Ctx>().spell.clone(), Some(WORDS));
            dev_eval(app.handle().clone());
            site::tidy();
            sync::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            call,
            import_read,
            startup,
            pick_text,
            pick_import,
            launch,
            reveal,
            log,
            pick,
            pdf,
            full_screen,
            pdf_print,
            open_url,
            door,
            sign_out,
            text_only,
            local_plays,
            typeset::typst_build,
            typeset::has_typst,
            site::site_status,
            site::site_door,
            site::site_connect,
            site::site_wait,
            site::site_forget,
            site::site_request,
            site::site_file,
            site::site_fetch,
            site::site_upload,
            site::site_room,
            site::site_update,
            site::site_update_install,
            sync::sync_status,
            sync::sync_agree,
            sync::sync_now,
            sync::sync_here,
            sync::sync_own,
            sync::sync_erase,
            sync::sync_clashes,
            sync::sync_settled,
        ])
        .build(tauri::generate_context!())
        .expect("the window could not open")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                sync::last(app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // loads the dictionary: seconds
    fn the_dictionary_carried_along_reads_turkish() {
        let words = dactile::spell::Speller::unpack(WORDS).unwrap();
        for good in ["kapıyı", "İstanbul", "yağıyor", "Rüzgâr"] {
            assert!(words.check(good), "{good}");
        }
        assert!(!words.check("dzrdu"));
        assert!(!words.suggest("kapiyi").is_empty());
    }
}
