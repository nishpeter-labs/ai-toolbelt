// Links: section tabs return to where the visitor was, links carry their settings, and a model page leads back to
// the results it came from.
import { $ } from './dom.js';
import { carry } from './addresses.js';

// Each section tab returns to the page, settings and scroll position the visitor last had in that section.
const lastIn = (tab) => {
  tab.dataset.tab ??= tab.getAttribute('href');
  try {
    const v = JSON.parse(sessionStorage.getItem(`tb-tab:${tab.dataset.tab}`));
    return typeof v?.url === 'string' && v.url.startsWith('/') && !v.url.startsWith('//') ? v : null;
  } catch {
    return null;
  }
};
{
  const mine = $('.mode-switcher a.mode-btn.active')?.getAttribute('href');
  const remember = () => {
    if (mine && mine !== '/')
      try {
        sessionStorage.setItem(
          `tb-tab:${mine}`,
          JSON.stringify({ url: location.pathname + location.search, y: Math.round(scrollY) }),
        );
      } catch {}
  };
  addEventListener('pagehide', remember);
  addEventListener(
    'click',
    (e) => {
      const a = e.target.closest?.('.mode-switcher a.mode-btn');
      if (!a || a.classList.contains('active') || e.defaultPrevented) return;
      remember();
      const v = lastIn(a);
      if (!v) return;
      a.href = v.url;
      try {
        sessionStorage.setItem('tb-return', JSON.stringify(v));
      } catch {}
    },
    true,
  );
}

// Where a link leads once it carries the visitor's settings. Worked out from the link as written, so coming Back to
// this page never leaves old settings on it. Nothing for links that open elsewhere, or the section tabs above.
const leadsTo = (a) => {
  if (!a || a.target || a.download || a.closest('.mode-switcher')) return null;
  a.dataset.href ??= a.getAttribute('href');
  return carry(new URL(a.dataset.href, location.href));
};
addEventListener(
  'click',
  (e) => {
    const a = e.target.closest?.('a[href]'),
      u = e.defaultPrevented ? null : leadsTo(a);
    if (u) a.setAttribute('href', u.origin === location.origin ? u.pathname + u.search + u.hash : u.href);
  },
  true,
);

// Pointing at a link, or touching it, starts loading its page. Chrome keeps that page for the click: the link is marked,
// and public/ahead.json tells Chrome to load marked links. Elsewhere it's fetched into the browser's cache, so the click
// only has to ask whether it changed. Just the page itself, about 30 KB, and not for someone saving data.
if (!navigator.connection?.saveData) {
  const asked = new Map(),
    minute = 60_000,
    keeps = HTMLScriptElement.supports?.('speculationrules');
  let soon;
  const reach = (e) => {
    clearTimeout(soon);
    const a = e.target.closest?.('a[href^="/"]'),
      u = a?.matches('.mode-btn') ? new URL(lastIn(a)?.url ?? a.dataset.tab, location.href) : leadsTo(a),
      to = u && u.pathname + u.search;
    if (!u || u.pathname === location.pathname || u.pathname.includes('.')) return;
    if (Date.now() - (asked.get(to) ?? 0) < minute) return;
    soon = setTimeout(() => {
      asked.set(to, Date.now());
      if (keeps) {
        a.setAttribute('href', to + u.hash);
        a.classList.add('ahead');
      } else fetch(to).catch(() => {});
    }, 50);
  };
  for (const on of ['mouseover', 'touchstart']) addEventListener(on, reach, { passive: true });
  // A finger that moves is scrolling.
  for (const off of ['touchmove', 'touchcancel']) addEventListener(off, () => clearTimeout(soon), { passive: true });
}

// A model page opened from a searched or filtered directory leads back to those results, through reloads and tabs.
addEventListener(
  'click',
  (e) => {
    const a = e.target.closest?.('a[href^="/models/"]');
    if (a && location.pathname === '/models' && location.search)
      try {
        sessionStorage.setItem(`tb-results:${a.pathname}`, location.pathname + location.search);
      } catch {}
  },
  true,
);
if (location.pathname.startsWith('/models/'))
  try {
    const back = sessionStorage.getItem(`tb-results:${location.pathname}`),
      link = $('a.model-back[href="/models"]');
    if (back?.startsWith('/models?') && link) {
      link.href = back;
      link.lastChild.textContent = ' Back to results';
    }
  } catch {}
