// Every command, as "Daha" lists them (TopLine.svelte), and the keys that do
// the same.

export type Act =
  | { do: "key"; id: string }
  | { do: "insert"; snippet: string; block: boolean };

export interface Command {
  tr: string;
  en: string;
  key: string;
  act: Act;
  /// Only where Typst is built in: the desktop.
  typst?: boolean;
  /// Only in a play of the old format, for who writes it.
  old?: boolean;
}

export interface List {
  tr: string;
  en: string;
  commands: Command[];
}

const k = (id: string): Act => ({ do: "key", id });
const ins = (snippet: string, block = true): Act => ({ do: "insert", snippet, block });
const b = (tr: string, en: string, key: string, act: Act): Command => ({ tr, en, key, act });

/// A command may stand in two lists: where one looks for it.
export const COMMANDS: List[] = [
  {
    tr: "Dosya",
    en: "File",
    commands: [
      b("Bilgi", "Info", "", k("info")),
      b("Kaydet", "Save", "Ctrl+S", k("save")),
      b("PDF derle", "Build the PDF", "F5", k("build")),
      { ...b("XeLaTeX ile PDF", "PDF with XeLaTeX", "", k("xelatex-pdf")), typst: true },
      b("Dosyalarım", "My files", "", k("files")),
      b("Görünüş ayarları", "Appearance", "", k("look")),
      b("Oyun ayarları", "Play settings", "", k("play-settings")),
      { ...b("Yeni biçime çevir", "Put into the new format", "", k("convert")), old: true },
      b("Şablon olarak kaydet", "Save as a template", "", k("save-template")),
      b("Dağıtım ve oyuncu kopyaları", "Casting and actors' copies", "F9", k("casting")),
      b("Notlu PDF kopyası", "A PDF copy with notes", "", k("notes-pdf")),
      b("Notlu Word kopyası", "A Word copy with notes", "", k("notes-docx")),
      b("Kapat", "Close", "Ctrl+W", k("close")),
    ],
  },
  {
    tr: "Giriş",
    en: "Home",
    commands: [
      b("Kaydet", "Save", "Ctrl+S", k("save")),
      b("Geri al", "Undo", "Ctrl+Z", k("undo")),
      b("Yinele", "Redo", "Ctrl+Y", k("redo")),
      b("Yapıştır", "Paste", "Ctrl+V", k("paste")),
      b("Kes", "Cut", "Ctrl+X", k("cut")),
      b("Kopyala", "Copy", "Ctrl+C", k("copy")),
      b("Hepsini seç", "Select all", "Ctrl+A", k("select-all")),
      b("Kalın", "Bold", "Ctrl+B", k("bold")),
      b("İtalik", "Italic", "Ctrl+I", k("italic")),
      b("Altı çizili", "Underline", "Ctrl+U", k("underline")),
      b("Küçük büyük harf", "Small caps", "", k("smallcaps")),
      b("Üst simge", "Superscript", "", k("superscript")),
      b("Biçimi temizle", "Clear formatting", "", k("plain-text")),
      b("Eylem", "Action", "", ins("\\action{‸}")),
      b("Sahne yönergesi", "Stage direction", "", ins("\\stagedir{‸}")),
      b("Replik içi", "Inside a line", "((", ins("\\ic{‸}", false)),
      b("Es", "Pause", "", ins("\\beat‸")),
      b("Dipnot", "Footnote", "", ins("\\dipnot{‸}", false)),
      b("Bul", "Find", "Ctrl+F", k("find")),
      b("Yazım", "Spelling", "Alt+S", k("spelling")),
      b("Ara", "Search", "Ctrl+K", k("search")),
      b("Komutlar", "Commands", "Ctrl+P", k("commands")),
      b("Kapak ve kişiler", "Cover and cast", "", k("cover-look")),
      b("PDF derle", "Build PDF", "F5", k("build")),
      b("Word'e aktar ve aç", "Export and open in Word", "", k("docx")),
      b("Dosyalarım", "My files", "", k("files")),
    ],
  },
  {
    tr: "Ekle",
    en: "Insert",
    commands: [
      b("Perde", "Act", "#perde", ins("#perde ‸")),
      b("Sahne", "Scene", "#sahne", ins("#sahne ‸")),
      b("Önsahne", "Prologue", "#önsahne", ins("#önsahne ‸")),
      b("Karakter", "Character", "", k("new-character")),
      b("Karakterler", "Cast", "Ctrl+O", k("cast")),
      b("Önsöz", "Preface", "#önsöz", ins("#önsöz\n\n‸")),
      b("Rejisöre notlar", "Director's notes", "#notlar", ins("#notlar\n\n‸")),
    ],
  },
  {
    tr: "Görünüm",
    en: "View",
    commands: [
      b("Sayfa", "Page", "F7", k("page")),
      b("Kaynak", "Source", "F2", k("source")),
      b("PDF", "PDF", "F12", k("pdf-panel")),
      b("Notlar", "Notes", "Ctrl+N", k("notes")),
      b("Sahne listesi", "Scene list", "", k("scene-list")),
      b("Satır numaraları", "Line numbers", "", k("line-numbers")),
      b("Büyüt", "Zoom in", "Ctrl++", k("zoom-in")),
      b("Küçült", "Zoom out", "Ctrl+−", k("zoom-out")),
      b("%100", "100%", "Ctrl+0", k("zoom-reset")),
      b("Daktilo", "Typewriter", "F3", k("typewriter")),
      b("Sahne odağı", "Scene focus", "F4", k("focus")),
      b("Soldur", "Dim", "F8", k("dim")),
      b("Tema", "Theme", "F6", k("theme")),
      b("Görünüş ayarları", "Appearance", "", k("look")),
      b("PDF'te göster", "Show in PDF", "Ctrl+'", k("pdf-show")),
    ],
  },
  {
    tr: "Oyun",
    en: "Play",
    commands: [
      b("Karakterler", "Cast", "Ctrl+O", k("cast")),
      b("Yeni karakter", "New character", "", k("new-character")),
      b("Pano", "Board", "Ctrl+G", k("board")),
      b("Özet", "Summary", "Alt+E", k("summary")),
      b("Böl", "Split", "Alt+B", k("split")),
      b("Birleştir", "Join", "Alt+J", k("join")),
      b("Başlık hizası", "Heading side", "", k("scene-align")),
      b("Dağıtım", "Casting", "F9", k("casting")),
      b("Ezber", "Memorize", "", k("memorize")),
      b("Oyun bilgisi", "Cover details", "Alt+İ", k("cover")),
    ],
  },
  {
    tr: "Notlar",
    en: "Notes",
    commands: [
      b("Panel", "Panel", "Ctrl+N", k("notes")),
      b("Buraya not", "Note here", "Alt+N", k("note-here")),
      b("Panodan", "Clipboard", "", k("notes-paste")),
      b("Dosyadan", "From a file", "", k("notes-file")),
      b("Notlu PDF", "PDF with notes", "", k("notes-pdf")),
      b("Notlu Word", "Word with notes", "", k("notes-docx")),
    ],
  },
  {
    tr: "Yardım",
    en: "Help",
    commands: [
      b("Tuşlar", "Keys", "F1", k("keys")),
      b("Komutlar", "Commands", "", k("guide")),
      b("Sürüm", "Version", "", k("about")),
    ],
  },
];
