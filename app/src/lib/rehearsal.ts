// The rehearsal: a play that is written together with someone new to
// Dactile. They write a line, the characters answer it, and the next thing
// is asked for where it is to be written. How far it is, is read from the
// play itself, so that leaving it midway or undoing is no trouble.
// Rehearsing.svelte.ts plays it on the page.
import type { Block, View } from "./api";

/// By its first scene (core's `templates.rs` starts it).
export const isRehearsal = (text: string) => /^##? .*/m.exec(text)?.[0].match(/^## (Boş Bir Tiyatro, Gece|An Empty Theatre, Night)$/) != null;

/// A line that writes itself; `who` null: a direction.
export interface Said {
  who: "ADA" | "BARAN" | "CEM" | null;
  text: string;
}
/// What they wrote that the play makes use of.
export interface Theirs {
  /// Baran's first words, as written.
  first: string;
  place: string;
  /// How Baran's line by the sea is said, "" for plainly.
  how: string;
}

/// The last beat: the play is over.
export const LAST = 5;

/// The words each beat ends on: with them in the play it was played.
const KEYS: [string, string][] = [
  ["Yazar? Orada mısın?", "Writer? Are you there?"],
  ["Kim var orada?", "Who's there?"],
  ["Baran, dikilme orada. Bir şey yap.", "Baran, don't just stand there. Do something."],
  ["Güzeldi. Ama hâlâ buradayız. Yazar, bizi başka bir yere yazsana.", "Nicely done. But we're still here. Writer, write us somewhere else."],
  ["Dekor parası da istemedi. Baran, bir şey söyle de sahne başlasın.", "And asked no money for the set. Baran, say something and start the scene."],
  ["Işık söner.", "The light goes out."],
];

/// Who opens the line they are to write on after each beat; "": nobody, the
/// line is empty.
export const OPENS = ["BARAN", "BARAN", "", "", "BARAN", null] as const;

/// What Ada makes of the first thing said.
function answer(tr: boolean, first: string): string {
  const l = (t: string, e: string) => (tr ? t : e);
  const words = first.split(/\s+/).length;
  if (/\?["”»)}]*$/.test(first)) return l("Soruları ben sorarım sanıyordum. Neyse, hoş geldin.", "I thought I asked the questions here. Well, welcome.");
  if (words <= 2) return l("Kısa konuşuyor. Sevdim bunu.", "A man of few words. I like him.");
  if (words >= 14) return l("Nefes al Baran. Daha ilk sözün.", "Breathe, Baran. It's only your first line.");
  return l("Bunu metinde görmemiştim. Sen mi ekledin, yazar?", "I never saw that in the script. Did you add it, writer?");
}

export function beat(n: number, tr: boolean, t: Theirs): Said[] {
  const l = (a: string, e: string) => (tr ? a : e);
  const key = KEYS[n][tr ? 0 : 1];
  switch (n) {
    case 0:
      return [
        { who: null, text: l("Işık yok. Bir kapı gıcırdar.", "No light. A door creaks.") },
        { who: "ADA", text: key },
      ];
    case 1:
      return [
        { who: "ADA", text: answer(tr, t.first) },
        { who: null, text: l("Karanlıkta bir merdiven devrilir.", "A ladder falls over in the dark.") },
        { who: "ADA", text: key },
      ];
    case 2:
      return [
        { who: "ADA", text: l("Işıkçı konuştu. Yirmi yılda ilk kez.", "The light man speaks. First time in twenty years.") },
        { who: "CEM", text: l("Söz veren olmadı ki. Kapı da kilitli bu arada.", "Nobody gave me a line. The door's locked, by the way.") },
        { who: "ADA", text: key },
      ];
    case 3:
      return [
        { who: "ADA", text: l("Yaptı! Yazınca yapıyor.", "He did it! You write it, he does it.") },
        { who: "CEM", text: key },
      ];
    case 4:
      return [
        { who: null, text: l("Işık yavaş yavaş açılır. Üçü de gözlerini kısar.", "The light comes up slowly. All three squint.") },
        { who: "CEM", text: `${t.place}. ${l("Şaka yapıyorsun.", "You're joking.")}` },
        { who: "BARAN", text: l("Bir satır yazdı, buradayız.", "One line, and here we are.") },
        { who: "ADA", text: key },
      ];
    default:
      return [
        {
          who: "CEM",
          text: t.how ? l(`Gördün mü, ${t.how} dedi. Demek oyuncu oluyor.`, `Hear that? He said it “${t.how}”. We have an actor.`) : l("Düz söyledi. Olsun, ilk gecesi.", "He said it plainly. Never mind, it's his first night."),
        },
        { who: "ADA", text: l("Peki bunun bir sonu var mı?", "And does this have an ending?") },
        { who: "BARAN", text: l("Var. İlk sözümle bitireceğim, ezberimde bir tek o var.", "It does. I'll end on my first line, it's the only one I know by heart.") },
        { who: "BARAN", text: t.first },
        { who: null, text: key },
      ];
  }
}

/// The last beat played; -1 before the first.
export function playedIn(text: string, tr: boolean): number {
  for (let n = LAST; n >= 0; n--) if (text.includes(KEYS[n][tr ? 0 : 1])) return n;
  return -1;
}

type Read = Pick<View, "blocks">;
/// What a block says, without its name, its marks or its parentheses.
function words(text: string, b: Block): string {
  const all = text.slice(b.from, b.to).trim();
  if (b.cls === "line") return all.slice(all.indexOf(":") + 1).trim();
  if (b.cls === "scene") return all.replace(/^#+/, "").trim();
  return all.replace(/^[(>]|[)<]$/g, "").trim();
}

/// What they wrote after beat `n` that answers it.
export function answered(n: number, view: Read, text: string, tr: boolean): Block | null {
  if (n < 0 || n >= LAST) return null;
  const at = text.lastIndexOf(KEYS[n][tr ? 0 : 1]);
  const after = view.blocks.filter((b) => b.from > at && words(text, b));
  const line = (name: string) => after.find((b) => b.cls === "line" && b.alias === name) ?? null;
  if (n === 1) return line("CEM");
  if (n === 2) return after.find((b) => /^(direction|stage|middir)$/.test(b.cls)) ?? null;
  if (n === 3) return after.find((b) => b.cls === "scene") ?? null;
  return line("BARAN");
}

export function theirs(view: Read, text: string, tr: boolean): Theirs {
  const said = (n: number) => {
    const b = playedIn(text, tr) >= n ? answered(n, view, text, tr) : null;
    return b ? words(text, b) : "";
  };
  const place = said(3).replace(/[.\s]+$/, "");
  return {
    first: said(0),
    place: place && place[0].toLocaleUpperCase(tr ? "tr" : "en") + place.slice(1),
    how: (/\(([^()]+)\)/.exec(said(4))?.[1] ?? "").trim().replace(/[.\s]+$/, ""),
  };
}

/// What is asked for after beat `n`, words between * the ones to press or
/// write; and which button of the writing bar it is.
export function asks(n: number, tr: boolean, phone: boolean, now: { speaker: string | null; line: string }): { text: string; button: string } {
  const l = (t: string, e: string) => (tr ? t : e);
  const ask = (text: string, button = "") => ({ text, button });
  switch (n) {
    case 0:
      return ask(l("Baran konuşacak. Ne istersen yaz, sonra *Enter*'a bas.", "Baran is to speak. Write what you like, then press *Enter*."));
    case 1:
      if (now.speaker === "CEM") return ask(l("Işıkçı Cem bu. Ona bir söz yaz, sonra *Enter*.", "This is Cem, who does the lights. Give him a line, then *Enter*."));
      return phone
        ? ask(l("Bu Baran değil. Aşağıdan *Cem*'e dokun, o konuşsun.", "That isn't Baran. Tap *Cem* below and let him speak."), "CEM")
        : ask(l("Bu Baran değil. Cem'in adı çıkana kadar *Tab*'a bas.", "That isn't Baran. Press *Tab* until Cem's name comes up."));
    case 2:
      return phone
        ? ask(l("Bu kez söz değil, hareket. Aşağıdan *Yönerge*'ye dokun, Baran'ın ne yaptığını yaz, sonra *Enter*.", "Not words this time, something done. Tap *Direction* below, write what Baran does, then *Enter*."), "direction")
        : ask(l("Bu kez söz değil, hareket. *(* aç, Baran'ın ne yaptığını yaz, sonra *Enter*: *(Baran kapıyı zorlar.)*", "Not words this time, something done. Open a *(* and write what Baran does, then *Enter*: *(Baran tries the door.)*"));
    case 3:
      if (/^##\s*$/.test(now.line)) return ask(l("Az kaldı: yanına bir de yer adı.", "Almost: a place beside it."), "scene");
      if (/^#(?!#)/.test(now.line)) return ask(l("Tek # perde açar. Sahne için bir tane daha koy.", "One # is an act. Put another for a scene."), "scene");
      return phone
        ? ask(l("Aşağıdan *Sahne*'ye dokun, yanına bir yer yaz, sonra *Enter*. Nereye istersen.", "Tap *Scene* below, write a place beside it, then *Enter*. Anywhere you like."), "scene")
        : ask(l("*##* yaz, yanına da bir yer, sonra *Enter*. Nereye istersen.", "Write *##* and a place beside it, then *Enter*. Anywhere you like."));
    case 4:
      return phone
        ? ask(l("Baran bunu nasıl söylüyor? Yazarken *Yönerge*'ye dokun, parantezin içine *gülerek* gibi bir şey yaz.", "How does Baran say it? As you write, tap *Direction* and put something like *laughing* in the parentheses."), "direction")
        : ask(l("Baran bunu nasıl söylüyor? Sözün içinde parantez aç: *(gülerek) Ayağım ıslandı.*", "How does Baran say it? Open a parenthesis within the line: *(laughing) My feet are wet.*"));
    default:
      return ask(phone ? l("Bitti.", "The end.") : l("Bitti. *F5*'e bas ya da", "The end. Press *F5*, or"));
  }
}
