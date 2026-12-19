// Up to four models picked for comparison, and everything that shows them: buttons, counts, links and the dock.
import { $, keep, say } from './dom.js';
import { actions } from './actions.js';

// Up to four models to compare, kept where today's site keeps them, so nothing a visitor picked is lost.
const work = (task) => {
  try {
    const v = JSON.parse(localStorage.getItem(`tb-task-v1-${task}`));
    return v && typeof v.query === 'string' ? v : null;
  } catch {
    return null;
  }
};
let memo = null;
export const picked = () =>
  memo ?? (new URLSearchParams(work('models')?.query ?? '').get('m') ?? '').split(',').filter(Boolean).slice(0, 4);
const hooks = [];
// Parts that show the picks elsewhere, such as the dock and search, redraw with them.
export const onMarks = (redraw) => hooks.push(redraw);
export const marks = () => {
  const ids = picked();
  for (const b of document.querySelectorAll('[data-do=compare]')) {
    const on = ids.includes(b.dataset.id);
    if (b.type === 'checkbox') {
      b.checked = on;
      b.closest('tr')?.classList.toggle('selected-model', on);
      continue;
    }
    b.setAttribute('aria-pressed', on);
    b.classList.toggle('btn-accent', on);
    const t = b.querySelector('span');
    if (t) t.textContent = on ? 'In compare' : 'Compare';
  }
  for (const c of document.querySelectorAll('[data-compare-count]')) {
    c.textContent = ids.length;
    c.closest('[data-compare-bar]')?.toggleAttribute('hidden', !ids.length);
  }
  for (const a of document.querySelectorAll('a[data-compare-link]'))
    a.href = `/compare${ids.length ? `?m=${ids.join(',')}` : ''}`;
  for (const redraw of hooks) redraw();
};
actions.compare = (el) => {
  const ids = picked(),
    id = el.dataset.id,
    removing = ids.includes(id);
  if (!removing && ids.length >= 4) return say('Compare holds up to 4 models. Remove one first.');
  const next = removing ? ids.filter((x) => x !== id) : [...ids, id];
  memo = next;
  keep('tb-task-v1-models', next.length ? JSON.stringify({ query: `m=${next.join('%2C')}`, time: Date.now() }) : null);
  keep('tb-compare', JSON.stringify(next));
  marks();
  say(!next.length ? 'Comparison cleared' : (removing ? 'Removed ' : 'Added ') + el.dataset.name);
};

// The compare dock: the picked models as chips, with links that carry them.
const dock = $('[data-compare-bar]');
const dockUp = () => {
  if (!dock) return;
  const ids = picked(),
    names = JSON.parse(dock.dataset.names),
    chips = dock.querySelector('.dock-chips');
  chips.replaceChildren(
    ...ids
      .filter((id) => names[id])
      .map((id) => {
        const chip = document.createElement('span'),
          x = document.createElement('button');
        chip.className = 'dock-chip';
        chip.textContent = names[id];
        Object.assign(x, { type: 'button', ariaLabel: `Remove ${names[id]}`, textContent: '×' });
        x.dataset.do = 'compare';
        x.dataset.id = id;
        x.dataset.name = names[id];
        chip.append(x);
        return chip;
      }),
  );
  dock.hidden = !ids.length;
  const est = dock.querySelector('[data-estimate-link]');
  if (est) est.href = `/cost${ids.length ? `?m=${ids.join(',')}` : ''}`;
};
onMarks(dockUp);
marks();
actions.uncompare = () => {
  memo = [];
  keep('tb-task-v1-models', null);
  keep('tb-compare', '[]');
  marks();
  say('Comparison cleared');
};
