// The rest of a page: words for one kind of visit, choices kept in the address, prices by date, long tables, the
// back-to-top button, and Home's own touches.
import { $, asked, keep, today } from './dom.js';
import { actions } from './actions.js';

{
  const e = asked.get('effort'),
    el = e && document.getElementById(`effort-${e}`);
  if (el?.type === 'radio') el.checked = true;
}

// Words for one kind of visit, such as someone with no budget, show when the address asks for them.
for (const el of document.querySelectorAll('[data-if]')) {
  const [k, v] = el.dataset.if.split('=');
  el.hidden = asked.get(k) !== v;
}
for (const el of document.querySelectorAll('[data-unless]')) {
  const [k, v] = el.dataset.unless.split('=');
  el.hidden = asked.get(k) === v;
}

// Choices that only show another part of the page live in the address, so a link keeps them.
for (const r of document.querySelectorAll('input[type=radio]')) if (asked.get(r.name) === r.value) r.checked = true;
addEventListener('change', ({ target: r }) => {
  if (r.type !== 'radio') return;
  const url = new URL(location);
  r.defaultChecked ? url.searchParams.delete(r.name) : url.searchParams.set(r.name, r.value);
  history.replaceState(history.state, '', url);
});

// "Always show full details" opens every long table, now and on later pages. A link straight to one opens it too.
const folds = (open) => {
  for (const d of document.querySelectorAll('details.full-details,details[data-full]')) d.open = open;
};
const opened = () => {
  try {
    return localStorage.getItem('tb-full-details') === '1';
  } catch {
    return false;
  }
};
for (const box of document.querySelectorAll('[data-do=details]')) box.checked = opened();
if (opened()) {
  folds(true);
  for (const r of document.querySelectorAll('[data-more]')) r.hidden = false;
  for (const b of document.querySelectorAll('[data-do=showall]')) b.remove();
}
const reveal = () => {
  const d = location.hash.length > 1 && document.getElementById(decodeURIComponent(location.hash.slice(1)));
  if (!d) return;
  for (let f = d.closest('details'); f; f = f.parentElement?.closest('details')) f.open = true;
  const own = d.matches('details') ? d : d.querySelector(':scope > details');
  if (own) own.open = true;
};
reveal();
addEventListener('hashchange', reveal);
actions.details = (el) => {
  keep('tb-full-details', el.checked ? '1' : null);
  for (const box of document.querySelectorAll('[data-do=details]')) box.checked = el.checked;
  folds(el.checked);
};

// Prices that change on a known day are both in the page. The visitor's own date picks one.
// A price or note with a date applies from that day: the one that doesn't apply yet, or any more, leaves the page.
for (const el of document.querySelectorAll('[data-from]')) if (today < el.dataset.from) el.remove();
for (const el of document.querySelectorAll('[data-until]')) if (today >= el.dataset.until) el.remove();

// Back to the top, once the page is long enough to need it.
const top = $('.back-to-top');
if (top)
  addEventListener(
    'scroll',
    () => {
      top.hidden = scrollY < 600;
    },
    { passive: true },
  );
actions.top = () =>
  scrollTo({ top: 0, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });

// Home: pick up the last thing this visitor was working on.
const resume = $('[data-continue]');
if (resume) {
  const kinds = {
    apps: ['/find', 'app search'],
    models: ['/compare', 'model comparison'],
    cost: ['/cost', 'monthly estimate'],
    local: ['/local', 'computer setup'],
  };
  // Only a record that makes sense: a known task, a sensible time, and the settings that task needs.
  const fine = {
    apps: (p) => /^(any|\d{1,4})$/.test(p.get('budget') ?? '') && p.has('job'),
    models: (p) => !!p.get('m'),
    cost: (p) => ['in', 'out', 'req'].every((k) => p.has(k) && Number(p.get(k)) >= 0),
    local: (p) => ['mac', 'cpu', 'gpu', 'shared'].includes(p.get('pc')) && Number(p.get('mem')) >= 2,
  };
  const last = Object.keys(kinds)
    .map((k) => {
      try {
        const v = JSON.parse(localStorage.getItem(`tb-task-v1-${k}`));
        return v &&
          typeof v.query === 'string' &&
          v.query.length <= 3000 &&
          Number.isSafeInteger(v.time) &&
          v.time >= 0 &&
          fine[k](new URLSearchParams(v.query))
          ? { k, ...v }
          : null;
      } catch {
        return null;
      }
    })
    .filter(Boolean)
    .sort((a, b) => b.time - a.time)[0];
  if (last) {
    const a = document.createElement('a');
    a.className = 'continue-task';
    a.href = `${last.k === 'apps' && last.matrix ? '/apps' : kinds[last.k][0]}?${last.query}`;
    a.textContent = `Continue your ${kinds[last.k][1]} →`;
    resume.append(a);
    resume.hidden = false;
  }
}

// Side by side there's room to read every plan at once.
if (matchMedia('(min-width:1001px)').matches && location.pathname.startsWith('/apps/')) {
  for (const d of document.querySelectorAll('.plans-grid .plan-card details')) d.open = true;
  for (const g of document.querySelectorAll('.plans-grid')) g.classList.add('is-wide');
}

// Home's two questions live in the address, so a link, a reload or Back shows the same answer.
{
  const q = new URLSearchParams(location.search),
    first = (name) => $(`input[name=${name}]`)?.value;
  for (const name of ['guide', 'often']) {
    const v = q.get(name),
      el = v && $(`input[name=${name}][value="${CSS.escape(v)}"]`);
    if (el) el.checked = true;
  }
  addEventListener('change', (e) => {
    const el = e.target;
    if (el.type !== 'radio' || !['guide', 'often'].includes(el.name) || location.pathname !== '/') return;
    const q = new URLSearchParams(location.search);
    if (el.value === first(el.name)) q.delete(el.name);
    else q.set(el.name, el.value);
    history.replaceState(history.state, '', `/${q.size ? `?${q}` : ''}`);
  });
}
