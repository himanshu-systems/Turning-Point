const tip = document.getElementById("tip");
const show = (el, x, y) => {
  tip.textContent = el.dataset.tip;
  tip.style.opacity = 1;
  tip.style.left = Math.max(8, Math.min(x + 14, innerWidth - tip.offsetWidth - 8)) + "px";
  tip.style.top = (y + 18 + tip.offsetHeight > innerHeight ? y - tip.offsetHeight - 10 : y + 18) + "px";
};
for (const el of document.querySelectorAll("[data-tip]")) {
  el.addEventListener("pointermove", (e) => show(el, e.clientX, e.clientY));
  el.addEventListener("pointerleave", () => (tip.style.opacity = 0));
  el.addEventListener("focus", () => { const r = el.getBoundingClientRect(); show(el, r.left, r.bottom - 18); });
  el.addEventListener("blur", () => (tip.style.opacity = 0));
}
