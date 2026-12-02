import { createHunt } from "./bughunt";
// Arka planda birkaç bug dolaşır (oyun başlatılamaz; sadece süs, ezilince +1)
const box = document.getElementById("lk")!;
createHunt({
  field: box, ambient: 3, top: 0.05, bottom: 10, shareUrl: location.href,
  text: { start: "", again: "", share: "", close: "", score: "", best: "", time: "", combo: "", go: "", first: "", ten: "", feature: "", miss: "", gold: "", over: "", newBest: "", rankLabel: "", ranks: [""], shareText: () => "" },
});
