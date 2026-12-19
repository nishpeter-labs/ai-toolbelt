// The page's tool: Rust compiled for the browser. This passes each change to it and puts the HTML it returns on the
// page, and fills in the parts of plain pages that follow the visitor's choices.
import { $, asked, elements, keep, patch, root, say, today } from './dom.js';
import { onlyCarried, passengers, savedQuery } from './addresses.js';
import { done } from './ready.js';
import { marks } from './compare.js';

export const main = $('[data-tool]'),
  parts = $('[data-parts]');
let ready;
export const tool = () =>
  (ready ??= import($('link[rel=modulepreload]')?.href ?? $('meta[name=tool-glue]').content).then(async (m) => {
    await m.default({ module_or_path: $('link[as=fetch]')?.href ?? $('meta[name=tool-wasm]').content });
    return m;
  }));
// Without its tool a page still shows its answer, but nothing on it can change. Say so rather than sit still.
const missing = () => say('This tool didn’t load. Check your connection, then reload the page.');
// A plan card elsewhere on the page wears the fit the tool worked out.
const fits = (at) => {
  const marks = new Map([...at.querySelectorAll('[data-fit]')].map((m) => [m.dataset.fit, m.dataset.fitLabel]));
  for (const c of document.querySelectorAll('[data-plan]')) {
    const label = marks.get(c.dataset.plan),
      pill = c.querySelector('.fit-pill');
    c.classList.toggle('is-fit', !!label);
    if (pill) {
      pill.hidden = !label;
      pill.textContent = label ?? '';
    }
    if (label && !matchMedia('(min-width:1001px)').matches) c.querySelector('details').open = true;
  }
  for (const a of document.querySelectorAll('a[data-keep-query]')) a.setAttribute('href', a.pathname + location.search);
};
// What a number box takes: "Use a number from 1 to 24."
const allowed = (el) => {
  const [least, most] = [el.min, el.max].map((n) => n && Number(n).toLocaleString('en-US')),
    kind = el.step === 'any' ? 'number' : 'whole number';
  return `Use a ${kind} ${most ? `from ${least || 0} to ${most}` : `of ${least} or more`}.`;
};
let sharing = false;
export let redraw = null;
if (main) {
  // A shared link opens as it was sent. When it would replace what this visitor saved, a bar offers the choice.
  const task = main.dataset.saved ?? (main.dataset.tool === 'find' ? 'apps' : null);
  const plain = (q) =>
    [...new URLSearchParams(q)]
      .filter(([k]) => k !== 'from')
      .map(([k, v]) => `${k}=${v}`)
      .sort()
      .join('&');
  const own = task && savedQuery(task);
  if (
    own &&
    location.search &&
    !onlyCarried() &&
    !location.search.includes('from=saved') &&
    plain(own) !== plain(location.search)
  ) {
    sharing = true;
    const bar = document.createElement('div'),
      note = document.createElement('strong'),
      back = document.createElement('a'),
      take = document.createElement('button');
    Object.assign(bar, { className: 'task-preview', role: 'group' });
    bar.setAttribute('aria-label', 'Shared settings');
    note.textContent = 'Shared with you';
    Object.assign(back, {
      href: `${location.pathname}?${own}`,
      textContent: 'Back to mine',
      className: 'task-preview-link',
    });
    Object.assign(take, { type: 'button', className: 'keep-task', textContent: 'Keep this' });
    take.addEventListener('click', () => {
      sharing = false;
      const q = location.search.slice(1);
      keep(`tb-task-v1-${task}`, JSON.stringify({ query: q, time: Date.now(), matrix: location.pathname === '/apps' }));
      if (task === 'models') {
        keep('tb-compare', JSON.stringify((new URLSearchParams(q).get('m') ?? '').split(',').filter(Boolean)));
        marks();
      }
      bar.remove();
      say('Saved as yours');
    });
    bar.append(note, back, take);
    const wrap = document.createElement('div');
    wrap.className = 'container shared-bar';
    wrap.append(bar);
    main.before(wrap);
    take.addEventListener('click', () => wrap.remove());
  }
  const show = (m, html) => {
    patch(main, elements(html));
    let url = m.address();
    const ride = passengers[location.pathname];
    if (ride) {
      const u = new URL(url, location.href),
        now = new URLSearchParams(location.search);
      for (const k of ride) if (now.has(k) && !u.searchParams.has(k)) u.searchParams.set(k, now.get(k));
      url = u.pathname + u.search;
    }
    if (url !== location.pathname + location.search) history.replaceState(history.state, '', url + location.hash);
    const focus = $('[data-focus]:not([data-seen])');
    if (focus) {
      focus.dataset.seen = '';
      focus.focus();
    }
    fits(main);
    marks();
  };
  const mine = () => {
    const q = main.dataset.saved && savedQuery(main.dataset.saved);
    return q ? `?${q}&from=saved` : '';
  };
  // An address with only the price settings carried from the last page still opens the visitor's saved work, priced that way.
  const opening = () => {
    if (!location.search) return mine();
    if (!onlyCarried()) return location.search;
    const q = new URLSearchParams(mine().slice(1));
    if (!q.size) return location.search;
    for (const [k, v] of new URLSearchParams(location.search)) q.set(k, v);
    return `?${q}`;
  };
  const start = (m) => show(m, m.open(location.pathname, opening(), today));
  redraw = (k, v) => tool().then((m) => show(m, m.change(k, v)), missing);
  // Opened on the computer this visitor saved: say so, and let them forget it.
  if (!location.search && main.dataset.saved === 'local' && mine()) {
    const note = document.createElement('p'),
      forget = document.createElement('button');
    note.className = 'local-remember container';
    note.textContent = 'Showing your saved computer. ';
    Object.assign(forget, { type: 'button', className: 'link-btn', textContent: 'Forget it' });
    forget.addEventListener('click', () => {
      keep('aitb.local.computer', null);
      keep('tb-task-v1-local', null);
      location.replace(location.pathname);
    });
    note.append(forget);
    main.before(note);
  }
  // The page's own script marked it as waiting when the address or saved work asks for more than it shows (frame.rs).
  const wait = () => delete root.dataset.wait;
  setTimeout(wait, 4000);
  // The page already shows the answer for a plain address. Settings in the address need the tool first.
  const begin = (m) => {
    if (location.search || mine() || document.body.dataset.built !== today) start(m);
    else m.open(location.pathname, '', today);
    wait();
    // A guide for the visitor's own system, unless the address names one.
    if (main.hasAttribute('data-os-guess') && !asked.has('os')) {
      const p = `${navigator.userAgentData?.platform ?? ''} ${navigator.platform ?? ''} ${navigator.userAgent}`;
      const os = /Win/i.test(p) ? 'windows' : /Linux|X11|CrOS/i.test(p) && !/Android/i.test(p) ? 'linux' : '';
      if (os) show(m, m.change('os', os));
    }
    done();
  };
  tool().then(begin, () => {
    wait();
    missing();
  });
  addEventListener('popstate', () => tool().then(start, missing));
  const change = (el, value) =>
    tool().then((m) => {
      const [key, set] = el.dataset.set.split('=');
      if (el.type === 'number' && !el.validity.valid) return;
      if (key === 'budget' && value === 'custom') show(m, m.change('custom', 'open'));
      else show(m, m.change(key, set ?? value ?? ''));
      const saved = m.saved();
      const task = main.dataset.saved ?? 'apps';
      if (saved != null && !sharing) {
        keep(
          `tb-task-v1-${task}`,
          saved ? JSON.stringify({ query: saved, time: Date.now(), matrix: location.pathname === '/apps' }) : null,
        );
        if (task === 'models') {
          keep('tb-compare', JSON.stringify((new URLSearchParams(saved).get('m') ?? '').split(',').filter(Boolean)));
          marks();
        }
        if (task === 'local' && saved) {
          const p = new URLSearchParams(saved);
          keep(
            'aitb.local.computer',
            JSON.stringify({
              device: p.get('pc'),
              gb: Number(p.get('mem')),
              os: p.get('os'),
              presetId: p.get('hw'),
              chipId: p.get('chip'),
              reserveGB: p.has('res') ? Number(p.get('res')) : null,
            }),
          );
        }
      }
      const to = el.dataset.goto && document.getElementById(el.dataset.goto);
      if (to) {
        to.focus({ preventScroll: true });
        to.scrollIntoView({ block: 'start' });
      }
    }, missing);
  main.addEventListener('click', (e) => {
    const el = e.target.closest('[data-set]');
    if (el && !/^(INPUT|SELECT)$/.test(el.nodeName))
      change(e.altKey && el.dataset.solo ? { dataset: { set: el.dataset.solo } } : el);
  });
  main.addEventListener('dblclick', (e) => {
    const el = e.target.closest('[data-solo]');
    if (el) change({ dataset: { set: el.dataset.solo } });
  });
  main.addEventListener('input', (e) => {
    const el = e.target;
    if (el.dataset.set) change(el, el.value);
  });
  // Once a number is settled its box shows the one in use, with a word on why when that isn't what was typed.
  main.addEventListener('change', (e) => {
    const el = e.target;
    if (el.type !== 'number' || !el.dataset.set) return;
    const why = el.validity.valid ? '' : allowed(el);
    tool().then(() => {
      if (why) say(why);
      el.value = el.getAttribute('value') ?? '';
    }, missing);
  });
  // Escape closes an open sheet, or an open menu and returns to its button.
  addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    const sheet = $('.is-open[data-set]');
    if (sheet) return change(sheet);
    const menu = main.querySelector('button[aria-expanded=true][aria-controls][data-set$="="]');
    if (menu) {
      const id = menu.getAttribute('aria-controls');
      change(menu).then(() => $(`[aria-controls="${id}"]`)?.focus());
    }
  });
} else if (parts && (location.search || (parts.dataset.saved && savedQuery(parts.dataset.saved)))) {
  // A plain page that follows the visitor's choices: the tool fills in only the parts that depend on them.
  const from = /^\/(find|for)\b/.test(
    document.referrer && new URL(document.referrer).origin === location.origin
      ? new URL(document.referrer).pathname
      : '',
  );
  const q = location.search || `?${savedQuery(parts.dataset.saved)}&from=saved`;
  tool().then((m) => {
    m.set_today?.(today);
    const got = elements(m.parts(location.pathname, q, from));
    for (const t of got.querySelectorAll('template[data-part]')) {
      const at = $(`[data-part="${t.dataset.part}"]`);
      if (at) patch(at, t.content);
    }
    fits(parts);
    done();
  });
}
if (!main)
  for (const a of document.querySelectorAll('a[data-keep-query]')) a.setAttribute('href', a.pathname + location.search);
