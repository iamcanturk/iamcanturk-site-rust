import { createHunt } from "./bughunt";
const box = document.querySelector<HTMLElement>(".lost")!;
const G = JSON.parse(box.dataset.game!);
const tpl = box.dataset.shareTpl!, lost = box.dataset.lost!, n = document.getElementById("lost-n")!;
const hunt = createHunt({
  field: box, ambient: 5, top: 0.05, bottom: 10, shareUrl: box.dataset.share!,
  text: { ...G, shareText: (s: number, r: string) => tpl.replace("999999", String(s)).replace("§", r) },
  onIdleSquash: (k) => { n.textContent = k >= 5 ? G.lostWin : lost.replace("999999", String(k)); n.classList.toggle("win", k >= 5); },
  onStart: () => box.classList.add("playing"), onEnd: () => box.classList.remove("playing"),
});
document.getElementById("lost-start")!.addEventListener("click", () => hunt.start());
