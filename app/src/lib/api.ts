// The Rust side's commands, typed. Most are the backend's (backend/src/
// commands.rs) and go through its one Tauri command, `call`; the desktop's
// own (src-tauri/src/lib.rs) are called by name.
import { invoke as tauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onSiteInvoke } from "./site/desk";
// The types the Rust side sends, written from it by `cargo test` (ts-rs).
import type { PlayCard } from "./bindings/PlayCard";
import type { Archived } from "./bindings/Archived";
import type { TemplateCard } from "./bindings/TemplateCard";
import type { PartLook } from "./bindings/PartLook";
import type { CoverForm } from "./bindings/CoverForm";
import type { Settings } from "./bindings/Settings";
import type { Viewer } from "./bindings/Viewer";
import type { Folder } from "./bindings/Folder";
import type { Spot } from "./bindings/Spot";
import type { Files } from "./bindings/Files";
import type { Preview } from "./bindings/Preview";
import type { Opened } from "./bindings/Opened";
import type { Converted } from "./bindings/Converted";
import type { Saved } from "./bindings/Saved";
import type { Chosen } from "./bindings/Chosen";
import type { Clash } from "./bindings/Clash";
import type { Mark } from "./bindings/Mark";
import type { Block } from "./bindings/Block";
import type { CastRow } from "./bindings/CastRow";
import type { PersonPage } from "./bindings/PersonPage";
import type { SaidLine } from "./bindings/SaidLine";
import type { Cover } from "./bindings/Cover";
import type { Head } from "./bindings/Head";
import type { View } from "./bindings/View";
import type { Card } from "./bindings/Card";
import type { Change } from "./bindings/Change";
import type { Merged } from "./bindings/Merged";
import type { NoteCard } from "./bindings/NoteCard";
import type { BuildResult } from "./bindings/BuildResult";
import type { KeyView } from "./bindings/KeyView";
import type { KeysView } from "./bindings/KeysView";
import type { GuideGroup } from "./bindings/GuideGroup";
import type { Roles } from "./bindings/Roles";
import type { Cue } from "./bindings/Cue";
import type { Memo } from "./bindings/Memo";
import type { Shown } from "./bindings/Shown";
import type { PlayLine } from "./bindings/PlayLine";
import type { Written } from "./bindings/Written";
import type { PlaySettings } from "./bindings/PlaySettings";
import type { Summary } from "./bindings/Summary";
import type { ScenePart } from "./bindings/ScenePart";
import type { LeftOff } from "./bindings/LeftOff";
import type { Made } from "./bindings/Made";
import type { Item } from "./bindings/Item";
import type { Checked } from "./bindings/Checked";
import type { Wall } from "./bindings/Wall";
import type { RoleRow } from "./bindings/RoleRow";
import type { SceneRow } from "./bindings/SceneRow";
export type { Converted, PersonPage, SaidLine, PlayCard, Archived, TemplateCard, PartLook, CoverForm, Settings, Viewer, Folder, Spot, Files, Preview, Opened, Saved, Mark, Block, CastRow, Cover, Head, View, Card, Change, Merged, NoteCard, BuildResult, KeyView, KeysView, GuideGroup, Roles, Cue, Memo, Shown, PlayLine, Written, PlaySettings, Summary, ScenePart, LeftOff, Made, Item, Checked, RoleRow, SceneRow, Wall };

/// A card or a note on the corkboard: its key, or a scene's heading while it
/// has none.
type BoardEnd = { key: string; at: number | null };
export type BoardEdit =
  | { kind: "hang"; what: BoardEnd; pos: [number, number] }
  | { kind: "note"; key: string; text: string; pos: [number, number] }
  | { kind: "thread"; a: BoardEnd; b: BoardEnd; color: string; text: string; front: boolean }
  | { kind: "unthread"; a: string; b: string };

import type { Spots } from "./pdf/places";

const DESKTOP = new Set([
  "import_read",
  "startup",
  "pick_text",
  "pick_import",
  "launch",
  "reveal",
  "log",
  "pick",
  "pdf",
  "full_screen",
  "pdf_print",
  "typst_build",
  "has_typst",
  "open_url",
  "door",
  "sign_out",
  // The browser's alone: the desktop has no accounts and no list of people.
  "people",
  "person_invite",
  "person_uninvite",
  "person_reset",
  "person_remove",
  "person_keep",
  "account",
  "account_name",
  "account_password",
  "account_mail",
  "account_out",
  "account_leave",
  "account_stay",
  "devices",
  "device_off",
  "projects",
  "project_create",
  "project_people",
  "project_member",
  "project_mode",
  "project_rename",
  "project_leave",
  "sharing",
  "share_start",
  "share_link",
]);

function invoke<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  const desktop = DESKTOP.has(name);
  // A linked site's play: to the site (site/desk.ts).
  const there = onSiteInvoke<T>(name, args ?? {}, desktop);
  if (there) return there;
  return desktop ? tauri<T>(name, args) : tauri<T>("call", { name, args: args ?? {} });
}



/// Typst's answer (`typeset.rs`): the PDF with where each line is in it, or
/// `tex`, that the play is for XeLaTeX because of what `left` names.
export type Typeset =
  /// `pdf` is the copy to print, of `copies` pages; `shown` the preview, whose
  /// the pages and the spots are.
  | { kind: "built"; pdf: string; copies: number; shown: string; pages: number; seconds: number; spots: Spots; left: string }
  | { kind: "tex"; left: string };

/// How the app and its page look.
export interface Look {
  page_size: number;
  line_spacing: number;
  page_width: number;
  page_zoom: number;
  animations: boolean;
  character_colors: boolean;
  tone: Settings["tone"];
  /// The day's theme and the night's: one of `color.ts` THEMES, or a seed.
  day_theme: string;
  night_theme: string;
  app_font: Settings["app_font"];
  page_face: string;
  names: Settings["names"];
  board: Settings["board"];
  band: Settings["band"];
}




/// A box of the PDF for a line: points from the page's top left.
export interface SyncPlace {
  page: number;
  x: number;
  y: number;
  width: number;
  height: number;
}



/// A project the person is in, on the start screen: its plays.
export interface ProjectHome {
  id: string;
  name: string;
  role: Role;
  mode: Mode;
  /// One play someone shared, not a project they started: it shows as a play.
  single?: boolean;
  /// Its plays' folder: where a new play of it goes.
  folder: string;
  plays: PlayCard[];
}

/// A reader reads and leaves notes; a viewer only reads.
export type Role = "admin" | "writer" | "reader" | "viewer";
/// Whether a play is only read by one who is this in it.
export const onlyReads = (r: Role | null | undefined) => r === "reader" || r === "viewer";
export type Mode = "turns" | "together";

/// A project as its members see it.
export interface Project {
  id: string;
  name: string;
  mode: Mode;
  role: Role | null;
  /// `by_link`: they opened their account by a play's link.
  members: { id: string; name: string; role: Role; by_link?: boolean }[];
  single?: boolean;
}

/// Who a play is shared with. No project yet: no one.
export interface Sharing {
  /// Where the play is: sharing moves it.
  path: string;
  project: Project | null;
  /// "Anyone with the link", while it is open; only its owner is told.
  link: { url: string; role: Role; notes: boolean } | null;
}

export interface Home {
  plays: PlayCard[];
  /// On the web: the projects the person is in.
  projects?: ProjectHome[];
  templates: TemplateCard[];
  settings: Settings;
  folder: Folder;
  /// What went wrong with the settings file.
  notice: string | null;
}









export interface Person {
  alias: string;
  name: string;
}







export type NoteRef = { i: number; id: string };





/// Who is signed in, where one signs in at all: in the browser. Their name,
/// if the site knows people by name.
export interface Door {
  name: string | null;
  /// The site's owner, who keeps its list of people.
  owner: boolean;
}

/// Someone with an account on the site.
export interface Person {
  id: string;
  name: string;
  role: string;
  /// Their address: for mail, signing in, and their Google account.
  mail: string;
  /// Whether the address is known to be theirs.
  checked: boolean;
  /// They opened the account themselves, from a play's link.
  by_link?: boolean;
  /// The second the account is erased, if it is to be.
  leaves?: number | null;
  /// Whether they have a password (or come in with Google alone).
  password: boolean;
}

/// The site's people, for its owner: accounts, invitations not taken up,
/// and whether the site sends mail.
export interface People {
  people: Person[];
  invited: { mail: string; name: string; ends: number }[];
  sends: boolean;
}

/// The signed-in person's own account.
/// A desktop linked to the account: a short name to take it off by, what it
/// calls itself, and the second its link ends.
export interface LinkedDevice {
  id: string;
  name: string;
  ends: number;
}

export interface Account extends Person {
  /// Whether the site has Google sign-in, and sends mail.
  google: boolean;
  sends: boolean;
  /// They took a copy of all their plays within the day.
  took: boolean;
  /// The site's owner is closing the account.
  sent: boolean;
  /// The plays and projects others go on writing after them.
  stays: string[];
}

export const api = {
  /// Null on the desktop, where nobody signs in.
  door: () => invoke<Door | null>("door"),
  signOut: () => invoke<void>("sign_out"),
  people: () => invoke<People>("people"),
  /// An invitation by mail; its link either way (a path on the site), and
  /// whether it was sent.
  personInvite: (mail: string, name: string) =>
    invoke<{ path: string; sent: boolean }>("person_invite", { mail, name }),
  personUninvite: (mail: string) => invoke<void>("person_uninvite", { mail }),
  /// A link for them to set a new password: its path on the site.
  personReset: (id: string) => invoke<{ path: string; days: number }>("person_reset", { id }),
  personRemove: (id: string) => invoke<void>("person_remove", { id }),
  personKeep: (id: string) => invoke<void>("person_keep", { id }),
  account: () => invoke<Account>("account"),
  accountName: (name: string) => invoke<{ name: string }>("account_name", { name }),
  accountPassword: (old: string, fresh: string) => invoke<void>("account_password", { old, new: fresh }),
  /// A link to the new address; it is theirs once they open it.
  accountMail: (mail: string) => invoke<void>("account_mail", { mail }),
  /// Out on every device, this one too.
  accountOut: () => invoke<void>("account_out"),
  /// The account to be erased in thirty days, their plays with it.
  accountLeave: (password: string) => invoke<void>("account_leave", { password }),
  accountStay: () => invoke<void>("account_stay"),
  /// The desktops linked to the account.
  devices: () => invoke<LinkedDevice[]>("devices"),
  deviceOff: (id: string) => invoke<void>("device_off", { id }),
  projects: () => invoke<Project[]>("projects"),
  projectCreate: (name: string) => invoke<Project>("project_create", { name }),
  /// Those one shares a project with already, to offer.
  projectPeople: () => invoke<{ id: string; name: string }[]>("project_people"),
  sharing: (path: string) => invoke<Sharing>("sharing", { path }),
  /// Makes one's own play a shared one, once it is saved and closed.
  shareStart: (path: string) => invoke<Sharing>("share_start", { path }),
  /// Opens the play's link as `role`, or closes it with null; `fresh`: a new
  /// one, and the old one is no longer good.
  shareLink: (path: string, role: Role | null, notes: boolean, fresh = false) => invoke<Sharing>("share_link", { path, role, notes, fresh }),
  /// Puts `who` (a member's id, or a user name or address as typed) in with
  /// `role`, or takes them out with null.
  projectMember: (id: string, who: string, role: Role | null) =>
    invoke<Project>("project_member", { id, who, role }),
  projectMode: (id: string, mode: Mode) => invoke<Project>("project_mode", { id, mode }),
  projectRename: (id: string, name: string) => invoke<Project>("project_rename", { id, name }),
  projectLeave: (id: string) => invoke<void>("project_leave", { id }),
  playImported: (path: string, on: boolean) => invoke<void>("play_imported", { path, on }),
  keys: () => invoke<KeysView>("keys_view"),
  guide: () => invoke<GuideGroup[]>("guide_view"),
  home: () => invoke<Home>("home"),
  settings: () => invoke<Settings>("settings"),
  set: (key: string, value: unknown) => invoke<void>("set_setting", { key, value }),
  preview: (path: string) => invoke<Preview>("preview", { path }),
  /// The last lines up to `at`, or to the play's end.
  leftOff: (path: string, at: number | null) => invoke<LeftOff>("left_off", { path, at }),
  /// A new play: in the plays folder, or in `folder` (a project's).
  create: (template: number, title: string, details: Record<string, string>, folder: string | null = null) =>
    invoke<string>("create", { template, title, details, folder }),
  coverRead: (text: string) => invoke<CoverForm>("cover_read", { text }),
  coverWrite: (text: string, form: CoverForm) => invoke<Made>("cover_write", { text, form }),
  /// The same of the open `.dakt` play, whose look is in its file.
  playCover: (text: string) => invoke<CoverForm>("play_cover", { text }),
  playCoverSet: (text: string, form: CoverForm) => invoke<Made>("play_cover_set", { text, form }),
  example: () => invoke<string>("example"),
  rehearsal: () => invoke<string>("rehearsal"),
  open: (path: string) => invoke<Opened>("open", { path }),
  close: () => invoke<void>("close"),
  /// `close`, with nothing written: a play only begun goes. A site older
  /// than this closes it.
  leave: () => invoke<void>("leave").catch(() => invoke<void>("close")),
  /// One side's words where both had changed the play: what the page has to
  /// change for it, when it is in the text.
  clashChoose: (text: string, clash: Clash, words: string) => invoke<Chosen>("clash_choose", { text, clash, words }),
  save: (text: string, force = false) => invoke<Saved>("save", { text, force }),
  saveTemplate: (text: string, name: string) => invoke<string>("save_template", { text, name }),
  view: (text: string) => invoke<View>("view", { text }),
  /// `view`, of a play in the new format.
  page: (text: string) => invoke<View>("page", { text }),
  /// A play to write from its first word: where it is.
  begin: (folder: string | null) => invoke<string>("begin", { folder }),
  /// Its file takes the title's name: where it is and what it is called now,
  /// if it moved.
  followTitle: () => invoke<[string, string] | null>("follow_title"),
  board: (text: string) => invoke<Card[]>("board", { text }),
  relocate: (text: string, card: number, to: number) =>
    invoke<Change | null>("relocate", { text, card, to }),
  build: () => invoke<BuildResult>("build"),
  notes: (text: string) => invoke<NoteCard[]>("notes_list", { text }),
  noteAdd: (text: string, at: number, author: string, body: string) =>
    invoke<NoteCard[]>("note_add", { text, at, author, body }),
  // A note by its id, and where it is for a site older than ids.
  noteSet: (text: string, n: NoteRef, state: string) => invoke<NoteCard[]>("note_set", { text, ...n, state }),
  noteSetMany: (text: string, ids: string[], state: string) => invoke<NoteCard[]>("note_set_many", { text, ids, state }),
  noteReply: (text: string, n: NoteRef, author: string, reply: string) =>
    invoke<NoteCard[]>("note_reply", { text, ...n, author, reply }),
  notesPaste: (reply: string, author: string) => invoke<Merged>("notes_paste", { reply, author }),
  pickText: () => invoke<string | null>("pick_text"),
  noteFix: (text: string, n: NoteRef) => invoke<Change[]>("note_fix", { text, ...n }),
  noteFixMany: (text: string, which: NoteRef[]) =>
    invoke<Made>("note_fix_many", { text, which: which.map((n) => n.i), ids: which.map((n) => n.id) }),
  noteAuthors: () => invoke<string[]>("note_authors"),
  startup: () => invoke<string | null>("startup"),
  pick: () => invoke<string | null>("pick"),
  pdf: (path: string) => invoke<ArrayBuffer>("pdf", { path }),
  fullScreen: (on: boolean) => invoke<void>("full_screen", { on }),
  pdfPrint: (path: string, first: number, last: number, copies: number) => invoke<void>("pdf_print", { path, first, last, copies }),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  syncView: (line: number, column: number) => invoke<SyncPlace[]>("sync_view", { line, column }),
  syncEdit: (pdf: string, page: number, x: number, y: number) => invoke<number>("sync_edit", { pdf, page, x, y }),
  misspelt: (text: string, from: number, to: number) => invoke<Checked>("misspelt", { text, from, to }),
  suggest: (word: string) => invoke<string[]>("suggest", { word }),
  learn: (word: string) => invoke<void>("learn", { word }),
  complete: (text: string, at: number, query: string, hash: boolean) =>
    invoke<Item[]>("complete", { text, at, query, hash }),
  verbs: (text: string) => invoke<string[]>("verbs", { text }),
  cast: (text: string, byLines: boolean) => invoke<CastEntry[]>("cast", { text, byLines }),
  suggestAlias: (text: string, name: string) => invoke<string>("suggest_alias", { text, name }),
  characterAdd: (text: string, form: CharacterForm, at: number | null) =>
    invoke<Made>("character_add", { text, form, at }),
  renames: (text: string, old: string, newAlias: string) => invoke<number>("renames", { text, old, new: newAlias }),
  characterEdit: (text: string, old: string, form: CharacterForm) =>
    invoke<Made>("character_edit", { text, old, form }),
  characterRemove: (text: string, alias: string) => invoke<Made>("character_remove", { text, alias }),
  castOthers: (text: string) => invoke<string>("cast_others", { text }),
  castOthersSet: (text: string, words: string) =>
    invoke<Made | null>("cast_others_set", { text, words }),
  characterMerge: (text: string, from: string, into: string) =>
    invoke<Made>("character_merge", { text, from, into }),
  characterShift: (text: string, alias: string, up: boolean) =>
    invoke<Made | null>("character_shift", { text, alias, up }),
  sceneParts: (text: string) => invoke<ScenePart[]>("scene_parts", { text }),
  /// "" for the scene's own colour again.
  sceneColor: (text: string, at: number, color: string) =>
    invoke<Change | null>("scene_color", { text, at, color }),
  corkboard: (text: string) => invoke<Wall>("corkboard", { text }),
  /// The changes are made in this order, each after the ones before it.
  corkboardEdit: (text: string, edit: BoardEdit) => invoke<Change[]>("corkboard_edit", { text, edit }),
  summaries: (text: string) => invoke<Summary[]>("summaries", { text }),
  summaryHere: (text: string, at: number) =>
    invoke<{ at: number; title: string; text: string }>("summary_here", { text, at }),
  summarySet: (text: string, at: number, summary: string) =>
    invoke<Change | null>("summary_set", { text, at, summary }),
  docxExport: (path: string, text: string) => invoke<string>("docx_export", { path, text }),
  /// The experimental PDF, set by the Typst built into the desktop, and
  /// opened: where it is, and what of the play was left as it is written.
  typstBuild: (path: string, text: string) => invoke<Typeset>("typst_build", { path, text, site: false }),
  /// The desktop has Typst; the browser doesn't.
  hasTypst: () => invoke<boolean>("has_typst"),
  notesPdf: (text: string) => invoke<string>("notes_pdf", { text }),
  notesDocx: (text: string) => invoke<string>("notes_docx", { text }),
  sceneAlignNext: (text: string) => invoke<Made>("scene_align_next", { text }),
  sceneSplit: (text: string, at: number) => invoke<Made>("scene_split", { text, at }),
  sceneJoin: (text: string, at: number) => invoke<Made>("scene_join", { text, at }),
  castingRoles: (text: string) => invoke<Roles>("casting_roles", { text }),
  castingPerson: (text: string, alias: string) => invoke<PersonPage | null>("casting_person", { text, alias }),
  castingEdit: (edit: CastingEdit) => invoke<void>("casting_edit", { edit }),
  castingCsv: (text: string) => invoke<string>("casting_csv", { text }),
  castingPdf: (text: string) => invoke<string>("casting_pdf", { text }),
  castingCopies: (text: string, kind: CopyKind) => invoke<[string, number]>("casting_copies", { text, kind }),
  memo: (text: string, role: string, at: number) => invoke<Memo>("memo", { text, role, at }),
  pickImport: () => invoke<string | null>("pick_import"),
  importRead: (path: string, ocr = false) => invoke<Shown>("import_read", { path, ocr }),
  importStop: () => invoke<void>("import_stop"),
  /// Pages read, of how many, while a book is read from its images.
  onOcr: (f: (done: number, total: number) => void) =>
    listen<[number, number]>("ocr", (e) => f(e.payload[0], e.payload[1])),
  importEdit: (edit: ImportEdit) => invoke<Shown>("import_edit", { edit }),
  importSample: (pdf: boolean) => invoke<Shown>("import_sample", { printed: pdf }),
  importDoc: () => invoke<{ text: string; page: string | null }[]>("import_doc"),
  importWrite: () => invoke<string>("import_write"),
  importVolume: () => invoke<PlayLine[]>("import_volume"),
  importWriteAll: (picked: number[], book: { title: string; front: boolean } | null) =>
    invoke<Written[]>("import_write_all", { picked, book }),
  bookPdf: (path: string) => invoke<string>("book_pdf", { path }),
  bookGather: (paths: string[], title: string) => invoke<string>("book_gather", { paths, title }),
  importDrop: () => invoke<void>("import_drop"),
  forkStart: (path: string, draft: string | null, today: string) => invoke<FormStart>("fork_start", { path, draft, today }),
  forkFile: (path: string, draft: string) => invoke<string>("fork_file", { path, draft }),
  copyStart: (title: string) => invoke<FormStart>("copy_start", { title }),
  titleFile: (title: string) => invoke<string>("title_file", { title }),
  renameStart: (path: string) => invoke<FormStart>("rename_start", { path }),
  playMake: (path: string, title: string | null, draft: string | null, file: string) => invoke<string>("play_make", { path, title, draft, file }),
  playRename: (path: string, title: string, file: string) => invoke<string>("play_rename", { path, title, file }),
  playConvert: (path: string) => invoke<Converted>("play_convert", { path }),
  playKeepOld: (path: string) => invoke<void>("play_keep_old", { path }),
  playDrafts: (path: string) => invoke<number>("play_drafts", { path }),
  playArchive: (path: string) => invoke<string>("play_archive", { path }),
  archive: () => invoke<Archived[]>("archive"),
  archiveBack: (path: string) => invoke<string>("archive_back", { path }),
  archiveErase: (path: string) => invoke<void>("archive_erase", { path }),
  playSettings: () => invoke<PlaySettings>("play_settings"),
  playWpm: (wpm: number | null) => invoke<void>("play_wpm", { wpm }),
  playUnlearn: (word: string) => invoke<void>("play_unlearn", { word }),
  launch: (path: string) => invoke<void>("launch", { path }),
  reveal: (path: string) => invoke<void>("reveal", { path }),
  files: (path: string) => invoke<Files>("files", { path }),
};




export type CastingEdit =
  | { kind: "actor"; alias: string; actor: string }
  | { kind: "new"; name: string }
  | { kind: "rename"; name: string }
  | { kind: "delete" }
  | { kind: "pick"; casting: number }
  | { kind: "wpm"; wpm: number }
  | { kind: "card"; alias: string; card: PersonCard };

/// What is kept about a character, beside the play.
export type PersonCard = Pick<PersonPage, "wants" | "against" | "notes" | "age" | "relations">;






export type ImportEdit =
  | { kind: "play"; i: number }
  | { kind: "info"; title: string; author: string }
  | { kind: "detail"; name: string; value: string }
  | { kind: "person"; i: number; name: string; alias: string }
  | { kind: "merge"; from: number; into: number }
  | { kind: "unmerge"; i: number }
  | { kind: "not-character"; i: number }
  | { kind: "mark"; from: number; to: number; page: string }
  | { kind: "scene"; from: number; to: number; on: boolean }
  | { kind: "start"; i: number }
  | { kind: "end"; i: number }
  | { kind: "add-play"; i: number; title: string }
  | { kind: "drop-play"; i: number }
  | { kind: "cast-page"; from: number; to: number }
  | { kind: "cast-list"; text: string };

export interface FormStart {
  title: string;
  draft: string;
  file: string;
}


export type CopyKind = "full" | "rehearsal" | "light";


/// A row of the cast panel (app/src-tauri/src/people.rs).
export interface CastEntry {
  group: boolean;
  alias: string;
  name: string;
  full: string;
  desc: string;
  star: boolean;
  kind: "cast" | "plain" | "hidden" | "member" | "group";
  lines: number;
  words: number;
}

export interface CharacterForm {
  name: string;
  alias: string;
  full: string;
  desc: string;
  star: boolean;
  in_table: boolean;
  hidden: boolean;
}




/// Before the window closes, `ready` runs to its end (a save still waiting):
/// the window stays if it answers false. The answer undoes the asking.
export function beforeClose(ready: () => Promise<boolean>): Promise<() => void> {
  return getCurrentWindow().onCloseRequested(async (e) => {
    if (!(await ready())) e.preventDefault();
  });
}
