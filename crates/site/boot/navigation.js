// Links: section tabs return to where the visitor was, links carry their settings, and a model page leads back to
// the results it came from.
import { $ } from './dom.js';
import { carry } from './addresses.js';

// Each section tab returns to the page, settings and scroll position the visitor last had in that section.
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
      try {
        a.dataset.tab ??= a.getAttribute('href');
        const v = JSON.parse(sessionStorage.getItem(`tb-tab:${a.dataset.tab}`));
        if (typeof v?.url === 'string' && v.url.startsWith('/') && !v.url.startsWith('//')) {
          a.href = v.url;
          sessionStorage.setItem('tb-return', JSON.stringify(v));
        }
      } catch {}
    },
    true,
  );
}

addEventListener(
  'click',
  (e) => {
    const a = e.target.closest?.('a[href]');
    if (!a || e.defaultPrevented || a.target || a.download || a.closest('.mode-switcher')) return;
    // Worked out from the link as written, so coming Back to this page never leaves old settings on it.
    a.dataset.href ??= a.getAttribute('href');
    const u = carry(new URL(a.dataset.href, location.href));
    a.setAttribute('href', u.origin === location.origin ? u.pathname + u.search + u.hash : u.href);
  },
  true,
);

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
