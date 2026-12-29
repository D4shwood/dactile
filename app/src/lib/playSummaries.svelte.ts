// The scenes' summaries as the writer keeps them (Alt+E): the ones there,
// and the form for the one being written. How they show: summaries.ts.
import { api, type Summary } from "./api";
import { setSummaries } from "./summaries";
import type { Desk } from "./desk";
import { backTo } from "./pointer";

export class PlaySummaries {
  all = $state<Summary[]>([]);
  /// The scene being summed up.
  form = $state<{ at: number; title: string; text: string } | null>(null);

  constructor(private d: Desk) {}

  private l(t: string, e: string) {
    return this.d.tr ? t : e;
  }

  refresh = async () => {
    const view = this.d.view;
    const doc = view.state.doc;
    const s = await api.summaries(doc.toString()).catch(() => [] as Summary[]);
    if (view.state.doc !== doc) return;
    this.all = s;
    view.dispatch({ effects: setSummaries.of(s) });
  };

  /// The summary of the cursor's scene.
  here = () => this.of(this.d.view.state.selection.main.head);

  /// The summary of the scene at `at`.
  of = async (at: number) => {
    if (this.d.locked) return;
    try {
      this.form = await api.summaryHere(this.d.view.state.doc.toString(), at);
    } catch (e) {
      this.d.say(String(e));
    }
  };

  done = async (text: string) => {
    const view = this.d.view;
    const f = this.form!;
    this.form = null;
    try {
      const c = await api.summarySet(view.state.doc.toString(), f.at, text);
      // The heading's id (%@k3), when it had none: hidden on the page.
      if (c) view.dispatch({ changes: { from: c.from, to: c.to, insert: c.insert }, userEvent: "input.summary" });
      await this.refresh();
      this.d.say(text.trim() ? this.l("Özet kaydedildi (PDF'e girmez).", "Summary kept (never printed).") : this.l("Özet silindi.", "Summary removed."));
    } catch (e) {
      this.d.say(String(e), true);
    }
    backTo(view);
  };
}
