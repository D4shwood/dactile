// The play's cover as the writer keeps it: its details and looks drawn on
// the page, and what the cover panel changes, written into the play.
import { untrack } from "svelte";
import type { Text } from "@codemirror/state";
import { api, type CoverForm, type Made } from "./api";
import { setCoverLook } from "./editor";
import type { Desk } from "./desk";

export class PlayCover {
  /// The cover's details and looks, as the play has them, drawn on the page;
  /// while the panel changes them, as it has them.
  info = $state<CoverForm | null>(null);
  /// The part picked in the cover panel.
  part = $state<string | null>(null);
  /// The details last written on a cover, offered for the next.
  last = $state<Record<string, string>>({});
  /// The cover's text the details were read from.
  private read = "";
  /// The panel's changes, not yet in the play.
  private timer: ReturnType<typeof setTimeout> | undefined;
  private writing: Promise<void> | null = null;

  constructor(
    private d: Desk,
    /// A change to the play's shape (the cast's way).
    private call: (f: () => Promise<Made | null>) => Promise<void>,
    last: Record<string, string>,
    /// The new format: the cover is the text on the page, its look is kept in
    /// the file and shows in the PDF.
    private dakt = false,
  ) {
    this.last = last;
    $effect(() => {
      void [d.side, this.part];
      untrack(this.show);
    });
    $effect(() => {
      if (d.side !== "cover") untrack(() => void this.settled());
    });
  }

  open = async (part: string | null) => {
    this.part = part ?? this.part ?? "coverstyle/title";
    // Clicked before the play's details were read: read them first.
    const text = this.d.view.state.doc.toString();
    try {
      if (this.dakt) this.info = await api.playCover(text);
      else this.info ??= await api.coverRead(text);
    } catch (e) {
      return this.d.say(String(e), true);
    }
    this.d.side = "cover";
  };

  /// The cover as drawn on the page: the details, and the part picked.
  show = () => {
    if (this.dakt) return;
    this.d.view?.dispatch({
      effects: setCoverLook.of(
        this.info ? { form: $state.snapshot(this.info), picked: this.d.side === "cover" ? this.part : null, tr: this.d.tr } : null,
      ),
    });
    // The part being changed stays in sight (Page.svelte keeps it clear of
    // a phone's panel).
    if (this.d.side === "cover") this.d.view?.dom.querySelector(".cm-cover-part.picked, .cm-cover .marked")?.scrollIntoView({ block: "nearest" });
  };

  /// The play's cover changed (or the play came): its details again, unless
  /// the panel's own are on their way into it.
  reread = async (doc: Text, to: number) => {
    if (this.dakt) {
      if (this.d.side !== "cover" || this.timer || this.writing) return;
      const f = await api.playCover(doc.toString()).catch(() => null);
      // Written in meanwhile: what is being typed stays.
      if (f && !this.timer && !this.writing && this.d.view.state.doc === doc && JSON.stringify(f) !== JSON.stringify($state.snapshot(this.info))) this.info = f;
      return;
    }
    const text = doc.sliceString(0, to);
    if (text === this.read || this.timer || this.writing) return;
    const f = await api.coverRead(doc.toString());
    if (this.d.view.state.doc !== doc) return;
    this.read = text;
    if (JSON.stringify(f) === JSON.stringify($state.snapshot(this.info))) return;
    this.info = f;
    this.show();
  };

  /// The panel changed something: on the page now, in the play in a moment.
  changed = () => {
    this.show();
    if (this.d.locked) return;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.write(), 600);
  };

  private async write() {
    clearTimeout(this.timer);
    this.timer = undefined;
    if (!this.info || this.d.locked) return;
    const f = $state.snapshot(this.info);
    const kept = Object.fromEntries(
      ["editedby", "copyrightnotice", "address", "email", "telephone"]
        .map((k) => [k, (f.fields[k] ?? "").trim()])
        .filter(([, v]) => v),
    );
    if (Object.keys(kept).length && JSON.stringify({ ...this.last, ...kept }) !== JSON.stringify(this.last)) {
      this.last = { ...this.last, ...kept };
      api.set("cover_last", this.last);
    }
    // The cursor stays where it was: the writing goes on in the panel.
    this.writing = this.call(async () => {
      const m = await (this.dakt ? api.playCoverSet : api.coverWrite)(this.d.view.state.doc.toString(), f);
      // Quietly: it is written as it is typed.
      return m && { ...m, cursor: null, message: "" };
    });
    await this.writing;
    this.writing = null;
  }

  /// The scene headings to the next side: middle, left, right.
  nextSide = async () => {
    await this.settled();
    const said = { left: ["solda", "on the left"], right: ["sağda", "on the right"], center: ["ortada", "in the middle"] };
    await this.call(async () => {
      const text = this.d.view.state.doc.toString();
      const f = await api.playCover(text);
      const side = f.side === "center" ? "left" : f.side === "left" ? "right" : "center";
      const m = await api.playCoverSet(text, { ...f, side });
      if (this.info) this.info.side = side;
      return { ...m, message: this.d.tr ? `PDF'te sahne başlıkları ${said[side][0]}.` : `Scene headings ${said[side][1]} in the PDF.` };
    });
  };

  /// What the panel changed goes in before anything else happens to the play.
  settled = async () => {
    if (this.timer) await this.write();
    else if (this.writing) await this.writing;
  };
}
