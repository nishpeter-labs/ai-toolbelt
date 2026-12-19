// Lists that narrow as you type or pick, and copying one as Markdown.
import { $, asked, clip, say } from './dom.js';
import { actions } from './actions.js';

// Lists that narrow as you type or pick. Rows carry the words to match in data-find (empty means their own text),
// and an attribute for each kind of pick, such as data-kind or data-lab, holding values split by "|".
export const words = (s) =>
  s
    .normalize('NFKD')
    .toLowerCase()
    .replace(/\p{M}/gu, '')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .replace(/\bchat gpt\b/g, 'chatgpt')
    .replace(/\bopen ai\b/g, 'openai')
    .trim();
// What a row says, worked out once. Typing asks again on every key, and Benchmarks has two thousand rows.
const known = new WeakMap();
const says = (el) => {
  if (!known.has(el)) known.set(el, words(el.dataset.find || el.textContent));
  return known.get(el);
};
const picks = (id) => {
  const by = new Map();
  for (const b of document.querySelectorAll(`[data-pick^="${id}="][aria-pressed=true]`))
    by.set(b.dataset.by ?? 'kind', b.dataset.pick.slice(id.length + 1));
  for (const c of document.querySelectorAll(`select[data-choose="${id}"]`)) by.set(c.dataset.by ?? 'kind', c.value);
  return [...by].filter(([, v]) => v && v !== 'all');
};
function narrow(list) {
  const id = list.id,
    box = $(`[data-filter="${id}"]`),
    q = words(box?.value ?? ''),
    terms = q.split(' '),
    by = picks(id),
    only = list.hasAttribute('data-only'),
    // One or two letters match almost everything, and opening it all would be slow and no help.
    opens = q.length > 2 || by.length > 0;
  const shown = [];
  for (const row of list.querySelectorAll('[data-find]')) {
    const hay = says(row);
    const ok =
      terms.every((t) => hay.includes(t)) && by.every(([k, v]) => (row.dataset[k] ?? '').split('|').includes(v));
    row.hidden = !ok;
    if (ok) shown.push(row);
    // While narrowing, what matches opens. Whatever the narrowing opened closes again when it ends.
    if (ok && opens)
      for (const d of row.querySelectorAll('details'))
        if (!d.open) {
          d.open = true;
          d.dataset.auto = '';
        }
    if (list.dataset.rows) {
      let hits = 0,
        all = 0;
      for (const tr of row.querySelectorAll(list.dataset.rows)) {
        all++;
        const hit = !!q && terms.every((t) => says(tr.cells[0]).includes(t));
        tr.classList.toggle('bm-row-match', hit);
        hits += hit;
        tr.hidden = only && !hit;
      }
      if (only && !hits) for (const tr of row.querySelectorAll(list.dataset.rows)) tr.hidden = false;
      const note = row.querySelector('[data-hits]');
      if (note)
        note.replaceChildren(
          hits
            ? Object.assign(document.createElement('strong'), { textContent: `${hits} of ${all} rows match` })
            : `${all} rows`,
        );
    }
  }
  for (const g of list.querySelectorAll('[data-group]')) {
    g.hidden = !g.querySelector('[data-find]:not([hidden])');
    if (opens && !g.hidden && !g.open) {
      g.open = true;
      g.dataset.auto = '';
    }
  }
  if (!opens)
    for (const d of list.querySelectorAll('details[data-auto]')) {
      d.open = false;
      delete d.dataset.auto;
    }
  for (const c of document.querySelectorAll(`[data-count="${id}"]`)) c.textContent = shown.length;
  for (const c of document.querySelectorAll(`[data-sites="${id}"]`))
    c.textContent = new Set(shown.map((r) => r.dataset.site)).size;
  for (const c of document.querySelectorAll(`[data-none="${id}"]`)) c.hidden = shown.length > 0;
  list.hidden = !shown.length;
  const url = new URL(location);
  if (box?.name)
    box.value.trim() ? url.searchParams.set(box.name, box.value.trim()) : url.searchParams.delete(box.name);
  for (const b of document.querySelectorAll(`[data-pick^="${id}="][name]`))
    if (b.getAttribute('aria-pressed') === 'true') {
      const v = b.dataset.pick.slice(id.length + 1);
      v === 'all' ? url.searchParams.delete(b.name) : url.searchParams.set(b.name, v);
    }
  if (![...document.querySelectorAll(`[data-pick^="${id}="][name][aria-pressed=true]`)].length)
    for (const b of document.querySelectorAll(`[data-pick^="${id}="][name]`)) url.searchParams.delete(b.name);
  for (const c of document.querySelectorAll(`select[data-choose="${id}"][name]`))
    c.value ? url.searchParams.set(c.name, c.value) : url.searchParams.delete(c.name);
  if (list.dataset.rows) only && q ? url.searchParams.set('match', '1') : url.searchParams.delete('match');
  history.replaceState(history.state, '', url);
}
const listOf = (el) =>
  document.getElementById((el.dataset.filter ?? el.dataset.pick ?? el.dataset.choose ?? el.dataset.list).split('=')[0]);
// The same pick can live in two places, such as a chart and a menu. Both follow.
const pickTo = (id, by, value) => {
  for (const b of document.querySelectorAll(`[data-pick^="${id}="]`))
    if ((b.dataset.by ?? 'kind') === by)
      b.setAttribute('aria-pressed', b.dataset.pick === `${id}=${value}` || (!value && b.dataset.pick === `${id}=all`));
  for (const c of document.querySelectorAll(`select[data-choose="${id}"]`))
    if ((c.dataset.by ?? 'kind') === by) c.value = value;
};
for (const box of document.querySelectorAll('[data-filter]')) {
  const v = asked.get(box.name);
  if (v) box.value = v;
  box.addEventListener('input', () => narrow(listOf(box)));
}
for (const c of document.querySelectorAll('select[data-choose]')) {
  const v = asked.get(c.name);
  if (v) pickTo(c.dataset.choose, c.dataset.by ?? 'kind', v);
  c.addEventListener('change', () => {
    pickTo(c.dataset.choose, c.dataset.by ?? 'kind', c.value);
    narrow(listOf(c));
  });
}
for (const b of document.querySelectorAll('[data-pick][name]'))
  if (asked.get(b.name)) pickTo(b.dataset.pick.split('=')[0], b.dataset.by ?? 'kind', asked.get(b.name));
for (const list of new Set([...document.querySelectorAll('[data-filter],[data-pick],[data-choose]')].map(listOf)))
  if (list) {
    if (list.dataset.rows && asked.get('match') === '1') list.setAttribute('data-only', '');
    if (location.search) narrow(list);
  }
actions.pick = (el) => {
  const [id, value] = [el.dataset.pick.split('=')[0], el.dataset.pick.slice(el.dataset.pick.indexOf('=') + 1)];
  pickTo(
    id,
    el.dataset.by ?? 'kind',
    el.hasAttribute('data-toggle') && el.getAttribute('aria-pressed') === 'true' ? '' : value,
  );
  narrow(listOf(el));
};
actions.clear = (el) => {
  const list = listOf(el),
    box = $(`[data-filter="${list.id}"]`);
  if (box) box.value = '';
  for (const b of document.querySelectorAll(`[data-pick^="${list.id}="]`)) pickTo(list.id, b.dataset.by ?? 'kind', '');
  list.removeAttribute('data-only');
  for (const d of list.querySelectorAll('details')) d.open = false;
  narrow(list);
};
actions.only = (el) => {
  const list = listOf(el);
  list.toggleAttribute('data-only');
  el.setAttribute('aria-pressed', list.hasAttribute('data-only'));
  narrow(list);
};
actions.openall = (el) => {
  const list = listOf(el),
    all = [...list.querySelectorAll('[data-find]:not([hidden]) details')],
    open = all.every((d) => d.open);
  for (const d of all) d.open = !open;
  for (const g of list.querySelectorAll('[data-group]')) g.open = !open;
  el.textContent = open ? 'Open all' : 'Close all';
};
actions.more = (el) => {
  el.closest('[data-more]')?.classList.add(el.closest('[data-more]').dataset.more);
  el.remove();
};
actions.share = () =>
  clip(location.href).then(
    () => say('Link copied'),
    () => say('Copy the address from your browser'),
  );
actions.markdown = (el) => {
  const rows = [...listOf(el).querySelectorAll('[data-md]')].filter((r) => !r.hidden && !r.closest('[hidden]'));
  const line = (cells) => `| ${cells.map((v) => (v || '—').replace(/\|/g, '\\|')).join(' | ')} |`,
    head = el.dataset.head.split('\t');
  const md = [line(head), line(head.map(() => '---')), ...rows.map((r) => line(r.dataset.md.split('\t')))].join('\n');
  clip(md).then(
    () => say(`Copied ${rows.length} rows as Markdown`),
    () => say('Copy blocked: select the text instead'),
  );
};
