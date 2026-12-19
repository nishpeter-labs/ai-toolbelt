// Taking things away: models as Markdown, CSV or JSON, any table as CSV, and charts that answer near a mark.
import { $, clip, say } from './dom.js';
import { actions } from './actions.js';
import { redraw, tool } from './tool.js';

const download = (text, name, type) => {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([text], { type }));
  a.download = name;
  a.click();
  URL.revokeObjectURL(a.href);
  say(`Downloaded ${name}`);
};
actions.export = (el) =>
  tool()
    .then(async (m) => {
      const kind = el.dataset.kind,
        text = (m._export ?? m.export)(kind.split('-')[0]);
      if (kind === 'json-file') {
        const ids = text.split(','),
          all = await (await fetch('/data/models.json')).json();
        const list = all.api_models ?? all.models ?? all;
        return download(
          JSON.stringify(ids.map((id) => list.find((x) => x.id === id)).filter(Boolean), null, 2),
          'ai-toolbelt-models.json',
          'application/json',
        );
      }
      if (kind === 'csv-file') return download(text, el.dataset.file ?? 'ai-toolbelt-models.csv', 'text/csv');
      const [lead, table] = text.includes('\n\n') ? text.split('\n\n') : ['', text];
      const rows = table.split('\n');
      const out =
        kind === 'md'
          ? (lead ? `${lead}\n\n` : '') +
            [rows[0], rows[0].replace(/[^\t]+/g, '---'), ...rows.slice(1)]
              .map(
                (l) =>
                  '| ' +
                  l
                    .split('\t')
                    .map((v) => v.replace(/\|/g, '\\|'))
                    .join(' | ') +
                  ' |',
              )
              .join('\n')
          : text;
      clip(out).then(
        () => say(`Copied ${rows.length - 1} models as ${kind === 'md' ? 'Markdown' : 'CSV'}`),
        () => say('Copy blocked: select the text instead'),
      );
    })
    .then(() => {
      if (el.closest('#model-downloads')) {
        redraw?.('exports', '');
        $('[aria-controls=model-downloads]')?.focus();
      }
    });

// On a chart, the nearest mark answers, so nobody has to land on one exactly.
const nearest = (e, reach) => {
  const field = e.target.closest?.('[data-near]');
  if (!field) return;
  const box = field.getBoundingClientRect();
  let best = null;
  for (const d of field.querySelectorAll('[data-x]')) {
    const dx = d.dataset.x * box.width - (e.clientX - box.left),
      away = d.dataset.y ? Math.hypot(dx, d.dataset.y * box.height - (e.clientY - box.top)) : Math.abs(dx);
    if (away < reach) {
      best = d;
      reach = away;
    }
  }
  if (best && best.getAttribute('aria-pressed') !== 'true' && !best.classList.contains('is-near')) best.click();
};
addEventListener(
  'pointermove',
  (e) => {
    if (e.pointerType === 'mouse') nearest(e, 34);
  },
  { passive: true },
);
addEventListener('pointerdown', (e) => nearest(e, 60), { passive: true });
// A table as CSV, read from the page itself.
actions.csv = (el) => {
  const cell = (v) => (/[",\n\r]/.test(v) ? `"${v.replace(/"/g, '""')}"` : v);
  const rows = [...el.closest('section').querySelectorAll('table tr')].map((tr) =>
    [...tr.cells].map((c) => cell(c.textContent)).join(','),
  );
  clip(rows.join('\n')).then(
    () => say(el.dataset.said),
    () => say('Copy blocked: select the text instead'),
  );
};
