// İçindekiler: okunan bölümün bağlantısı işaretlenir
const links = [...document.querySelectorAll<HTMLAnchorElement>(".toc a")];
const heads = links.map((a) => document.getElementById(decodeURIComponent(a.hash.slice(1)))).filter((h): h is HTMLElement => !!h);
if (heads.length) {
  const mark = () => {
    let cur = heads[0];
    for (const h of heads) if (h.getBoundingClientRect().top < innerHeight * 0.3) cur = h;
    links.forEach((a) => a.classList.toggle("on", a.hash === "#" + cur.id));
  };
  addEventListener("scroll", mark, { passive: true }); mark();
}
