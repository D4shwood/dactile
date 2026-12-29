// How a `.dakt` play is written, for Help: what core/src/dakt/mod.rs reads,
// in the writer's words.
import type { GuideGroup } from "./api";

export function marks(tr: boolean): GuideGroup[] {
  const l = (t: string, e: string) => (tr ? t : e);
  const m = (name: string, what: string, example = "") => ({ name, what, example });
  return [
    {
      name: l("Konuşma", "Speech"),
      entries: [
        m("ADA:", l("Satır başında, kişi listesindeki bir ad ve iki nokta: sözü Ada söyler. Söz boş satıra kadar sürer.", "At a line's start, a name from the cast list and a colon: Ada speaks. Her speech runs to an empty line."), l("ADA: Kapıyı kim açık bıraktı?", "ADA: Who left the door open?")),
        m("(…)", l("Sözün içinde, nasıl söylendiği.", "Within a speech, how it is said."), l("ADA: Gel. (güler) Hadi gel.", "ADA: Come. (laughs) Come on.")),
      ],
    },
    {
      name: l("Yönerge", "Directions"),
      entries: [
        m("(…)", l("Kendi satırında, sahnede olan.", "On a line of its own, what happens on stage."), l("(Işıklar açılır.)", "(Lights up.)")),
        m("> … <", l("Sayfanın ortasında duran yönerge.", "A direction in the middle of the page."), l("> Karlı bir dağ köyü. <", "> A village in the snow. <")),
        m("> …", l("Sağa yaslanan yönerge.", "A direction on the right."), l("> Rüzgârın sesi artar.", "> The wind rises.")),
      ],
    },
    {
      name: l("Başlıklar", "Headings"),
      entries: [
        m("##", l("Sahne. Numarası kendiliğinden gelir.", "A scene. Its number comes by itself."), l("## Değirmen — Akşam", "## The mill — Evening")),
        m("## [2.1]", l("Numarasını senin verdiğin sahne.", "A scene with a number you give it."), l("## [2.1] Değirmen", "## [2.1] The mill")),
        m(l("## Önsahne:", "## Prologue:"), l("Numarasız ön sahne.", "A scene before the first, with no number."), l("## Önsahne: Meydan", "## Prologue: The square")),
        m("#", l("Perde.", "An act."), l("# Kar Yağarken", "# While It Snows")),
        m(l("# Önsöz", "# Preface"), l("Kendi sayfasında önsöz.", "A preface on a page of its own.")),
        m(l("# Notlar", "# Notes"), l("Kendi sayfasında rejisöre notlar.", "Notes for the director, on a page of their own.")),
      ],
    },
    {
      name: l("Kişiler", "Characters"),
      entries: [
        m(l("Kişiler:", "Characters:"), l("Altında her satırda bir kişi. Yalnızca bu listedekiler konuşur.", "One person a line under it. Only those on this list speak."), l("ADA — Değirmenci", "ADA — The miller")),
        m("ADA*", l("Başrol: son hâlin kapağında da yazar.", "A lead: named on the final copy's cover too."), l("ADA* — Değirmenci", "ADA* — The miller")),
        m("ADA (…)", l("Kişiler sayfasında görünen ad.", "The name the cast page shows."), l("ADA (Ada Hanım) — Değirmenci", "ADA (Mrs Ada) — The miller")),
        m("(ADA)", l("Konuşur ama kişiler sayfasında yoktur.", "Speaks, but isn't on the cast page.")),
        m(l("Köylüler:", "Villagers:"), l("Bir grup. Üyeleri altında, iki boşluk içeriden yazılır.", "A group. Its members go under it, two spaces in."), l("Köylüler:\n  BARAN\n  CEM", "Villagers:\n  BARAN\n  CEM")),
        m(l("Diğerleri:", "Others:"), l("Yalnızca topluca anılanlar.", "Those named only together."), l("Diğerleri: Askerler, çocuklar", "Others: Soldiers, children")),
      ],
    },
    {
      name: l("Yazı", "Text"),
      entries: [
        m("*…*", l("İtalik. Ctrl+I", "Italic. Ctrl+I"), l("*yine* mi", "*again*")),
        m("**…**", l("Kalın. Ctrl+B", "Bold. Ctrl+B")),
        m("_…_", l("Altı çizili. Ctrl+U", "Underlined. Ctrl+U")),
        m("^[…]", l("Dipnot.", "A footnote."), l("taş^[Değirmen taşı.]", "the stone^[A millstone.]")),
        m("===", l("Kendi satırında: yeni sayfa.", "On a line of its own: a new page.")),
        m("\\", l("Önüne konduğu işaret sıradan bir harf olur.", "The mark after it is an ordinary letter."), "\\*"),
      ],
    },
  ];
}
