// Addresses: settings a link carries to the next page, the work a visitor saved, and old addresses that moved.
import { $, asked } from './dom.js';

// Settings that go with the visitor between related pages: a task and budget among the app pages, prices and workload
// among the model pages, a computer among the Local AI pages. A link that names a setting keeps its own.
const COST = ['in', 'out', 'req', 'cache', 'batch', 'cur', 'fx', 'date'];
const GROUPS = [
  [/^\/(find|apps)$|^\/(apps|for)\//, ['job', 'budget', 'need', 'usage', 'reports']],
  [/^\/(models|pro|compare|cost)$|^\/models\//, ['effort', ...COST]],
  [/^\/local(\/models|\/setup)?$|^\/local\/models\//, ['pc', 'mem', 'task', 'os', 'ctx', 'rt', 'hw', 'res', 'chip']],
];
export const carry = (u) => {
  if (u.origin !== location.origin || u.hash) return u;
  const here = location.pathname,
    to = u.pathname,
    from = new URLSearchParams(location.search),
    q = new URLSearchParams(u.search);
  const add = (k, v) => {
    if (v != null && !q.has(k)) q.set(k, v);
  };
  // A link's sample workload gives way to the one the visitor is already pricing.
  if (to === '/cost' && here !== '/cost' && q.get('example') === '1' && from.has('in'))
    for (const k of ['in', 'out', 'req', 'example']) q.delete(k);
  for (const [group, keys] of GROUPS) if (group.test(here) && group.test(to)) for (const k of keys) add(k, from.get(k));
  if (/^\/(cost|compare)$/.test(here) && /^\/(cost|compare)$/.test(to)) add('m', from.get('m'));
  if (/^\/(models|pro)$/.test(here) && /^\/(models|pro)$/.test(to)) for (const k of ['q', 'labs']) add(k, from.get(k));
  if (here.startsWith('/for/') && to === '/find') add('job', here.slice(5));
  if (to.startsWith('/for/')) q.delete('job');
  // An estimate keeps the workload this visitor last priced, when the page they're on doesn't name one.
  if (to === '/cost' && !q.has('in')) {
    const mine = new URLSearchParams(savedQuery('cost') ?? '');
    for (const k of ['in', 'out', 'req', 'example']) add(k, mine.get(k));
  }
  u.search = q.toString();
  return u;
};
// Model pages keep the price settings they were opened with, so the next page still has them.
export const onlyCarried = () =>
  location.search.length > 1 &&
  [...new URLSearchParams(location.search).keys()].every((k) => k === 'effort' || COST.includes(k));
export const passengers = { '/models': COST, '/pro': [...COST, 'q'], '/compare': COST };
// Old and short addresses lead on to where the page is now. Old Home links with finder settings open the finder.
const moved = $('#moved'),
  to = moved && JSON.parse(moved.textContent)[location.pathname.replace(/\/$/, '')];
if (to) location.replace(to + location.search + location.hash);
if (location.pathname === '/' && ['job', 'budget', 'need', 'usage'].some((k) => asked.has(k)))
  location.replace(`/find${location.search}`);
// A computer saved before tasks were kept as addresses.
const savedComputer = () => {
  const v = JSON.parse(localStorage.getItem('aitb.local.computer'));
  if (!v?.device || !(v.gb >= 2)) return null;
  const q = new URLSearchParams({ pc: v.device, mem: Math.round(v.gb) });
  if (v.os) q.set('os', v.os);
  if (v.presetId) q.set('hw', v.presetId);
  if (v.chipId) q.set('chip', v.chipId);
  if (typeof v.reserveGB === 'number') q.set('res', v.reserveGB);
  return q.toString();
};
// What a visitor saved before, as the address it had.
export const savedQuery = (task) => {
  try {
    const v = JSON.parse(localStorage.getItem(`tb-task-v1-${task}`));
    if (v && typeof v.query === 'string') return v.query;
    if (task === 'local') return savedComputer();
    // Comparisons saved before tasks were kept this way.
    const old = task === 'models' && JSON.parse(localStorage.getItem('tb-compare') || '[]');
    return Array.isArray(old) && old.length
      ? 'm=' +
          old
            .filter((x) => typeof x === 'string')
            .slice(0, 4)
            .join(',')
      : null;
  } catch {
    return null;
  }
};
