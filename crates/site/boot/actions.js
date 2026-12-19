// What a control marked data-do does when clicked. Each part of the loader adds its own actions to this list.
import { $, clip, keep, root, say } from './dom.js';

export const actions = {
  theme() {
    const t = root.dataset.theme === 'dark' ? 'light' : 'dark';
    root.dataset.theme = t;
    keep('tb-theme', t);
    $('meta[name=theme-color]').content = t === 'dark' ? '#0b0b0c' : '#f5f4f0';
    themeWords();
  },
  copy: (el) =>
    clip(el.dataset.copy[0] === '/' ? location.origin + el.dataset.copy : el.dataset.copy).then(
      () => say(el.dataset.said ?? (el.dataset.copy[0] === '/' ? 'Link copied' : `Copied: ${el.dataset.copy}`)),
      () => say('Copy the address from your browser'),
    ),
  show: (el) => {
    const [k, v] = el.dataset.show.split('=');
    for (const b of document.querySelectorAll(`[data-show^="${k}="]`)) b.setAttribute('aria-pressed', b === el);
    for (const x of document.querySelectorAll(`[data-${k}]`)) x.hidden = x.dataset[k] !== v;
  },
  showall: (el) => {
    for (const r of el.closest('.table-shell, section').querySelectorAll('[data-more]')) r.hidden = false;
    el.remove();
  },
  reveal: (el) => {
    const to = document.getElementById(el.dataset.target);
    to.hidden = !to.hidden;
    el.setAttribute('aria-expanded', !to.hidden);
  },
};
addEventListener('click', (e) => {
  const el = e.target.closest?.('[data-do]');
  if (el && actions[el.dataset.do]) actions[el.dataset.do](el);
});
// Theme buttons say what they'll do.
const themeWords = () => {
  const next = root.dataset.theme === 'dark' ? 'light' : 'dark';
  for (const b of document.querySelectorAll('button[data-do=theme]'))
    b.setAttribute('aria-label', `Switch to ${next} theme`);
};
themeWords();
