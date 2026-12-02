import { play } from "./site";
const a = document.getElementById("mail") as HTMLAnchorElement | null;
if (a) {
  const addr = `${a.dataset.u}@${a.dataset.d}`;
  a.textContent = addr; a.href = `mailto:${addr}`;
  (document.getElementById("mail-btn") as HTMLAnchorElement).href = `mailto:${addr}`;
  const copy = document.getElementById("mail-copy")!, label = copy.textContent;
  copy.addEventListener("click", () => {
    navigator.clipboard?.writeText(addr).then(() => { copy.textContent = copy.dataset.done!; play("confirm", .4); setTimeout(() => (copy.textContent = label), 1600); }, () => {});
  });
}
