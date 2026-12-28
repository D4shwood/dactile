// From the start screen into a play: the words left off go from where they
// are read there to where they stand on the page, the title to the top line,
// and the rest of one screen fades into the other. What is seen going is a
// picture of the start screen over the play's own, which is ready and takes
// the keys from the first moment.

const EASE = "cubic-bezier(0.22, 0.8, 0.24, 1)";
/// As long as the going takes, and the page is waited for at the most.
const GOES = 520;
const WAITS = 1200;

let ready: (() => void) | null = null;

/// The page stands where it was left: called by the play's own screen.
export function arrived() {
  ready?.();
}

const still = () => document.documentElement.dataset.animations === "off" || matchMedia("(prefers-reduced-motion: reduce)").matches;

/// Where `words` start in `el`, or the first letters of them that are there:
/// the page may have marks among them.
function placeOf(el: Element, words: string): DOMRect | null {
  const nodes: Text[] = [];
  const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) nodes.push(walk.currentNode as Text);
  const all = nodes.map((n) => n.data).join("");
  for (const n of [24, 8, 3]) {
    let at = words.length ? all.indexOf(words.slice(0, n)) : -1;
    if (at < 0) continue;
    for (const node of nodes) {
      if (at < node.data.length) {
        const r = document.createRange();
        r.setStart(node, at);
        r.setEnd(node, at + 1);
        return r.getBoundingClientRect();
      }
      at -= node.data.length;
    }
  }
  return null;
}

interface Goes {
  el: HTMLElement;
  words: string;
}

/// Takes the picture, just before the play's screen comes, and lets it go
/// once the play is there. Nothing when the start screen isn't there, or
/// with the animations off.
export function openFrom(path: string) {
  const start = document.querySelector<HTMLElement>(".start.modern");
  if (!start || still()) return;
  const main = start.querySelector("main");
  const ghost = start.cloneNode(true) as HTMLElement;
  ghost.inert = true;
  ghost.setAttribute("aria-hidden", "true");
  Object.assign(ghost.style, { position: "fixed", inset: "0", zIndex: "40", pointerEvents: "none" });
  document.body.append(ghost);
  const scroller = ghost.querySelector("main");
  if (scroller && main) scroller.scrollTop = main.scrollTop;

  const mine = [...ghost.querySelectorAll<HTMLElement>("[data-play]")].find((e) => e.dataset.play === path);
  const title = mine?.querySelector<HTMLElement>("[data-title]") ?? null;
  const lines = [...(mine?.querySelectorAll<HTMLElement>("[data-line]") ?? [])].map((p) => {
    const [who, said] = [...p.children] as HTMLElement[];
    return { who: { el: who, words: who.textContent ?? "" }, said: { el: said, words: said.textContent ?? "" } };
  });
  // Everything but what goes along fades, wherever it is in the tree.
  const kept = [title, ...lines.flatMap((x) => [x.who.el, x.said.el])].filter((e) => e !== null);
  const fade = (el: Element) => {
    if (kept.includes(el as HTMLElement)) return;
    if (kept.some((k) => el.contains(k))) {
      for (const c of el.children) fade(c);
      return;
    }
    el.animate({ opacity: 0 }, { duration: 180, easing: "ease-out", fill: "forwards" });
  };
  fade(ghost);

  const go = () => {
    clearTimeout(late);
    ready = null;
    void take(ghost, title, lines).finally(() => ghost.remove());
  };
  const late = setTimeout(go, WAITS);
  ready = go;
}

async function take(ghost: HTMLElement, title: HTMLElement | null, lines: { who: Goes; said: Goes }[]) {
  const all: Animation[] = [];
  // The title goes up out of what scrolls, which would cut it off.
  const scroller = ghost.querySelector("main");
  if (scroller) {
    const by = scroller.scrollTop;
    scroller.style.overflow = "visible";
    scroller.style.transform = `translateY(${-by}px)`;
  }
  const move = (el: HTMLElement, to: DOMRect | null, size: number, there: Element | null) => {
    const from = placeOf(el, el.textContent ?? "");
    if (!from || !to || to.bottom < 0 || to.top > innerHeight) {
      all.push(el.animate({ opacity: 0 }, { duration: 200, fill: "forwards" }));
      return;
    }
    const box = el.getBoundingClientRect();
    const by = size / parseFloat(getComputedStyle(el).fontSize);
    el.style.transformOrigin = `${from.left - box.left}px ${from.top - box.top}px`;
    const transform = `translate(${to.left - from.left}px, ${to.top - from.top}px) scale(${by})`;
    all.push(el.animate({ transform: ["none", transform] }, { duration: GOES, easing: EASE, fill: "forwards" }));
    // The page's own words take over once these are in their place: they come
    // under them first, so there is no moment without either.
    all.push(el.animate([{ opacity: 1 }, { opacity: 1, offset: 0.85 }, { opacity: 0 }], { duration: GOES, fill: "forwards" }));
    if (there) all.push(there.animate([{ opacity: 0 }, { opacity: 0, offset: 0.75 }, { opacity: 1, offset: 0.9 }, { opacity: 1 }], { duration: GOES }));
  };
  const sizeAt = (el: Element) => parseFloat(getComputedStyle(el).fontSize);

  // From the last line up: each above the one after it.
  const page = [...document.querySelectorAll<HTMLElement>(".writer .cm-content .cm-line")];
  let below = page.length;
  for (const { who, said } of [...lines].reverse()) {
    // A direction is written with its parentheses there, not always here.
    const forms = [said.words, said.words.replace(/^\(|\)$/g, "")];
    const has = (e: HTMLElement) => forms.some((w) => w.length > 0 && (e.textContent ?? "").includes(w.slice(0, 24)));
    const middle = innerHeight / 2;
    const off = (e: HTMLElement) => Math.abs(e.getBoundingClientRect().top - middle);
    const found = page.slice(0, below).filter(has);
    const line = below === page.length ? found.sort((a, b) => off(a) - off(b))[0] : found.at(-1);
    if (line) below = page.indexOf(line);
    const words = line ? (forms.find((w) => placeOf(line, w)) ?? "") : "";
    move(said.el, line ? placeOf(line, words) : null, line ? sizeAt(line) : 0, line ?? null);
    const name = line && who.words ? placeOf(line, who.words) : null;
    const size = line?.querySelector("[class*='name']") ?? line;
    if (who.words) move(who.el, name, size ? sizeAt(size) : 0, null);
  }
  const top = document.querySelector<HTMLElement>(".writer header .play");
  if (title) move(title, top ? placeOf(top, top.textContent ?? "") : null, top ? sizeAt(top) : 0, top);
  else document.querySelector(".writer main")?.animate({ transform: ["translateY(14px)", "none"] }, { duration: GOES, easing: EASE });
  const bg = getComputedStyle(ghost).backgroundColor;
  all.push(ghost.animate({ backgroundColor: [bg, "transparent"] }, { duration: 320, delay: 60, easing: "ease-in-out", fill: "both" }));
  await Promise.all(all.map((a) => a.finished.catch(() => {})));
}
