// Animasyonlu favicon: lacivert karedeki logonun üzerinden sitenin pixel bug'ı yürüyerek geçer.
// Tarayıcılar favicon dosyasının kendi animasyonunu oynatmadığı için kareler canvas'ta çizilip
// <link rel="icon"> adresi değiştirilir (Chrome, Edge, Firefox). Safari sabit favicon.svg'yi gösterir.
const S = 32; // tuval boyutu
const BUG: [number, number, number, number, string][] = [
  [2, 0, 1, 1, "#a4b5ff"], [6, 0, 1, 1, "#a4b5ff"], [3, 1, 3, 1, "#3ddc84"], [1, 2, 7, 1, "#2bb56b"],
  [3, 2, 1, 1, "#0b0d18"], [5, 2, 1, 1, "#0b0d18"], [0, 3, 9, 3, "#3ddc84"], [4, 3, 1, 3, "#1f8a52"], [1, 6, 7, 1, "#2bb56b"],
];
const LEGS = [
  [[0, 7], [2, 7], [6, 7], [8, 7]],
  [[1, 7], [3, 7], [5, 7], [7, 7]],
];

function frame(ctx: CanvasRenderingContext2D, step: number) {
  ctx.clearRect(0, 0, S, S);
  // zemin + logo karesi
  ctx.fillStyle = "#0b0d18"; ctx.fillRect(0, 0, S, S);
  ctx.fillStyle = "#a4b5ff"; ctx.fillRect(11, 6, 14, 14);
  ctx.fillStyle = "#4f6bff"; ctx.fillRect(6, 2, 14, 14);
  // bug: soldan sağa yürür (2 px ölçek, bacaklar her karede yer değiştirir); geçince bir süre sadece logo kalır
  const cycle = 34, t = step % cycle;
  if (t >= 22) return;
  const k = 2, x = -18 + t * 2, y = 14 + (t % 2);
  const px = (bx: number, by: number, c: string) => { ctx.fillStyle = c; ctx.fillRect(x + bx * k, y + by * k, k, k); };
  for (const [bx, by, w, h, c] of BUG) for (let i = 0; i < w; i++) for (let j = 0; j < h; j++) px(bx + i, by + j, c);
  for (const [bx, by] of LEGS[t % 2]) px(bx, by, "#2bb56b");
}

export function animateFavicon() {
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const link = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
  if (!link || /^((?!chrome|android|firefox|edg).)*safari/i.test(navigator.userAgent)) return;
  const cv = document.createElement("canvas"); cv.width = cv.height = S;
  const ctx = cv.getContext("2d"); if (!ctx) return;
  link.type = "image/png";
  let step = 0;
  const tick = () => { frame(ctx, step++); link.href = cv.toDataURL("image/png"); };
  tick();
  setInterval(tick, 160);
}
