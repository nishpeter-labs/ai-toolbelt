// Quick search, and the definitions it can open. Focus goes back where it came from when either closes.
import { $, keep } from './dom.js';
import { actions } from './actions.js';
import { words } from './lists.js';
import { onMarks, picked } from './compare.js';

// Quick search: pages, models, apps, computers and terms, from a small file fetched the first time.
let found = [],
  at = 0,
  index;
const box = $('#search-box'),
  list = $('#cmd-listbox'),
  searchSaid = $('#search-said');
const recent = () => {
  try {
    return JSON.parse(localStorage.getItem('tb-recent') || '[]')
      .filter((r) => r && typeof r.to === 'string')
      .slice(0, 5);
  } catch {
    return [];
  }
};
const BONUS = {
  Model: 8,
  'Local model': 8,
  App: 7,
  'Local hardware': 6,
  Page: 5,
  Local: 5,
  'Coding tool': 5,
  Shortlist: 4,
  'Use case': 3,
  Action: 2,
  Glossary: 0,
};
const loadIndex = () =>
  (index ??= fetch($('meta[name=search-index]').content)
    .then((r) => r.json())
    .then((all) =>
      all.map(([kind, title, sub, to, find, model, scores]) => ({
        kind,
        title,
        sub,
        to,
        model,
        scores: Object.fromEntries(
          (scores ?? '')
            .split(' ')
            .filter(Boolean)
            .map((p) => p.split(':')),
        ),
        t: words(title),
        tight: words(title).replaceAll(' ', ''),
        s: words(sub),
        hay: words(`${title} ${sub} ${find}`),
      })),
    ));
const head = (text, clear) => {
  const row = document.createElement('div'),
    cell = document.createElement('div');
  row.role = 'row';
  cell.role = 'gridcell';
  cell.className = 'cmd-section-head';
  const s = document.createElement('span');
  s.textContent = text;
  cell.append(s);
  if (clear) {
    const b = document.createElement('button');
    Object.assign(b, { type: 'button', className: 'cmd-clear-btn', textContent: 'Clear' });
    b.dataset.do = 'forget';
    cell.append(b);
  }
  row.append(cell);
  return row;
};
const holding = (terms) => found.filter((e) => terms.every((t) => e.hay.includes(t)));
// How many slips turn one word into another: a letter missed, added, wrong, or swapped with the next.
const slips = (a, b) => {
  let before,
    last = Array.from({ length: b.length + 1 }, (_, j) => j);
  for (let i = 1; i <= a.length; i++) {
    const row = [i];
    for (let j = 1; j <= b.length; j++) {
      row[j] = Math.min(last[j] + 1, row[j - 1] + 1, last[j - 1] + (a[i - 1] !== b[j - 1]));
      if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1])
        row[j] = Math.min(row[j], before[j - 2] + 1);
    }
    [before, last] = [last, row];
  }
  return last[b.length];
};
/** The word from a title that was probably meant. Short words and numbers have to be right. */
const meant = (term) => {
  if (found.some((e) => e.hay.includes(term))) return term;
  if (term.length < 4 || /\d/.test(term)) return null;
  let best = null,
    least = term.length > 7 ? 3 : 2;
  for (const word of new Set(found.flatMap((e) => e.t.split(' '))))
    if (Math.abs(word.length - term.length) < least) {
      const n = slips(term, word);
      if (n < least) [best, least] = [word, n];
    }
  return best;
};
/** What a search finds: every word, else the name written as one word ("gpt6.2"), else the nearest spelling. */
const look = (q) => {
  const terms = q.split(' '),
    tight = q.replaceAll(' ', '');
  let hits = holding(terms);
  if (!hits.length) hits = found.filter((e) => e.tight.includes(tight));
  if (hits.length) return { q, hits };
  const spelt = terms.map(meant);
  return spelt.every(Boolean) ? { q: spelt.join(' '), hits: holding(spelt) } : { q, hits };
};
function draw() {
  const typed = words(box.value),
    { q, hits } = typed ? look(typed) : { q: typed },
    rows = [];
  if (!q) {
    const r = recent(),
      pages = found.filter((e) => (e.kind === 'Page' || e.kind === 'Local') && !r.some((x) => x.to === e.to)),
      acts = found.filter((e) => e.kind === 'Action');
    rows.push(
      ...(r.length ? [head('Recent', true), ...r.map((x) => ({ ...x, kind: 'Recent' }))] : []),
      head('Pages'),
      ...pages,
      head('Actions'),
      ...acts,
    );
  } else {
    const scored = hits
      .map((e) => {
        let s = 10 + (BONUS[e.kind] ?? 0);
        s +=
          e.t === q
            ? 100
            : e.t.startsWith(q)
              ? 80
              : e.t.includes(` ${q}`)
                ? 65
                : e.t.includes(q)
                  ? 50
                  : e.s.includes(q)
                    ? 25
                    : 0;
        return { e, s };
      })
      .sort((a, b) => b.s - a.s || a.e.title.localeCompare(b.e.title))
      .slice(0, 18)
      .map((x) => x.e);
    if (q !== typed) rows.push(head(`Showing results for “${q}”`));
    rows.push(...scored);
  }
  const items = rows.filter((r) => !(r instanceof Element));
  at = Math.min(at, Math.max(0, items.length - 1));
  const ids = picked();
  let n = -1;
  list.replaceChildren(
    ...(items.length
      ? rows.map((r) => {
          if (r instanceof Element) return r;
          n++;
          const row = document.createElement('div'),
            cell = document.createElement('div'),
            a = document.createElement('a'),
            left = document.createElement('span'),
            text = document.createElement('span'),
            t = document.createElement('strong'),
            s = document.createElement('small'),
            pill = document.createElement('span');
          Object.assign(row, { role: 'row', id: `cmd-opt-${n}`, className: `cmd-row${n === at ? ' active' : ''}` });
          row.setAttribute('aria-selected', n === at);
          cell.role = 'gridcell';
          cell.style.cssText = 'display:flex;flex:1;min-width:0';
          Object.assign(a, { className: 'cmd-item', href: r.to });
          a.dataset.title = r.title;
          a.dataset.sub = r.sub;
          left.className = 'cmd-item-left';
          t.textContent = r.title;
          // With an effort level picked, a model shows its score at that level.
          const level = new URLSearchParams(location.search).get('effort'),
            score = level && r.scores?.[level];
          s.textContent = score
            ? r.sub.replace(/Index [\d.]+/, `Index ${score} at ${level[0].toUpperCase() + level.slice(1)}`)
            : r.sub;
          text.append(t, s);
          left.append(text);
          pill.className = 'pill';
          pill.textContent = r.kind === 'Local' ? 'Local AI' : r.kind;
          a.append(left, pill);
          cell.append(a);
          row.append(cell);
          if (r.model) {
            const c = document.createElement('div'),
              b = document.createElement('button'),
              on = ids.includes(r.model);
            c.role = 'gridcell';
            c.style.display = 'flex';
            Object.assign(b, {
              type: 'button',
              className: `cmd-cmp-btn${on ? ' active' : ''}`,
              textContent: on ? '✓' : '+',
              title: on ? 'Remove from compare' : 'Add to compare',
              ariaLabel: (on ? 'Remove ' : 'Add ') + r.title + (on ? ' from compare' : ' to compare'),
            });
            b.dataset.do = 'compare';
            b.dataset.id = r.model;
            b.dataset.name = r.title;
            c.append(b);
            row.append(c);
          }
          row.addEventListener('mousemove', (e) => {
            if ((e.movementX || e.movementY) && at !== +row.id.slice(8)) {
              at = +row.id.slice(8);
              draw();
            }
          });
          return row;
        })
      : [
          Object.assign(document.createElement('p'), {
            textContent: `No matches for “${box.value}”. Try a lab, model or graphics card.`,
            className: 'cmd-none',
          }),
        ]),
  );
  box.setAttribute('aria-activedescendant', items.length ? `cmd-opt-${at}` : '');
  searchSaid.textContent = q ? `${items.length} result${items.length === 1 ? '' : 's'}` : '';
  $(`#cmd-opt-${at}`)?.scrollIntoView({ block: 'nearest' });
}
let searchFrom = null;
actions.search = () => {
  const s = $('#search');
  if (!s) return;
  searchFrom = document.activeElement;
  s.showPopover();
  box.value = '';
  at = 0;
  box.focus();
  loadIndex().then((all) => {
    found = all;
    draw();
  });
};
actions.forget = () => {
  keep('tb-recent', null);
  draw();
};
box?.addEventListener('input', () => {
  at = 0;
  draw();
});
box?.addEventListener('keydown', (e) => {
  const rows = list.querySelectorAll('.cmd-row');
  if (!rows.length) return;
  const move = { ArrowDown: at + 1, ArrowUp: at - 1 + rows.length, Home: 0, End: rows.length - 1 }[e.key];
  if (move != null) {
    e.preventDefault();
    at = move % rows.length;
    draw();
  } else if (e.key === 'Enter') {
    e.preventDefault();
    rows[at].querySelector('a').click();
  }
});
list?.addEventListener('click', (e) => {
  const a = e.target.closest('a.cmd-item');
  if (!a) return;
  keep(
    'tb-recent',
    JSON.stringify(
      [
        { title: a.dataset.title, sub: a.dataset.sub, to: a.getAttribute('href') },
        ...recent().filter((r) => r.to !== a.getAttribute('href')),
      ].slice(0, 5),
    ),
  );
  $('#search').hidePopover();
  const term = a.getAttribute('href').match(/^\/methods#term-(.+)$/),
    here = term && document.getElementById(`term-${term[1]}`);
  if (here?.popover !== undefined && here?.showPopover) {
    e.preventDefault();
    here.showPopover();
  }
});
if (list)
  onMarks(() => {
    if ($('#search:popover-open')) draw();
  });

// A definition takes focus to its close button when it opens, and hands it back to the word that opened it when it closes.
let termFrom = null;
document.addEventListener(
  'toggle',
  (e) => {
    const box = e.target;
    // Closing search hands focus back to where it was, or to the word whose definition search replaced.
    if (box.id === 'search' && e.newState === 'closed') {
      if (document.activeElement && document.activeElement !== document.body && !box.contains(document.activeElement))
        return;
      const back = searchFrom?.isConnected && searchFrom.checkVisibility?.() !== false ? searchFrom : termFrom;
      back?.focus();
      searchFrom = null;
      return;
    }
    if (!box.id?.startsWith('term-')) return;
    if (e.newState === 'open') {
      termFrom = document.activeElement;
      box.querySelector('[popovertargetaction=hide]')?.focus();
    } else if (
      termFrom?.isConnected &&
      (!document.activeElement || document.activeElement === document.body || box.contains(document.activeElement))
    ) {
      termFrom.focus();
      termFrom = null;
    }
  },
  true,
);
