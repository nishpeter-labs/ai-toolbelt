// The helpers every part of the loader uses: finding things, remembering settings, turning a tool's HTML into
// elements, copying, and telling the visitor what happened.
export const root = document.documentElement,
  $ = (s, at = document) => at.querySelector(s);
export const keep = (key, value) => {
  try {
    value == null ? localStorage.removeItem(key) : localStorage.setItem(key, value);
  } catch {}
};

// All text from the tools is escaped in Rust. This is the one place that turns it into elements.
const policy = globalThis.trustedTypes?.createPolicy('toolbelt', { createHTML: (html) => html });
export const elements = (html) => {
  const t = document.createElement('template');
  t.innerHTML = policy ? policy.createHTML(html) : html;
  return t.content;
};

// Folds the visitor opened or closed themselves. A redraw leaves them that way.
const held = new WeakSet();
addEventListener(
  'click',
  (e) => {
    const fold = e.target.closest?.('summary')?.parentElement;
    if (fold) held.add(fold);
  },
  true,
);

/** Makes `now` the same as `next`, touching only what differs, so focus, typing and open notes survive. */
export function patch(now, next) {
  let at = now.firstChild;
  for (const want of [...next.childNodes]) {
    const key = want.dataset?.key;
    let have = at;
    if (key) {
      have = [...now.children].find((c) => c.dataset.key === key);
      if (have && have !== at) {
        now.insertBefore(have, at);
        at = have;
      }
    }
    if (!have || have.nodeName !== want.nodeName || (have.dataset?.key ?? '') !== (key ?? '')) {
      now.insertBefore(want, at);
      continue;
    }
    at = have.nextSibling;
    if (have.nodeType !== 1) {
      if (have.data !== want.data) have.data = want.data;
      continue;
    }
    for (const { name } of [...have.attributes])
      if (!want.hasAttribute(name) && !(name === 'open' && have.nodeName === 'DETAILS')) have.removeAttribute(name);
    for (const { name, value } of want.attributes)
      if (have.getAttribute(name) !== value && !(name === 'open' && held.has(have))) have.setAttribute(name, value);
    if (have.nodeName === 'INPUT') {
      have.checked = want.checked;
      if (have !== document.activeElement && have.value !== want.value) have.value = want.value;
    }
    patch(have, want);
    if (have.nodeName === 'SELECT') have.value = [...want.options].find((o) => o.defaultSelected)?.value ?? have.value;
  }
  while (at) {
    const gone = at;
    at = at.nextSibling;
    gone.remove();
  }
}

export const today = new Date().toLocaleDateString('en-CA');
// Copies text; a missing or blocked clipboard ends in the same message as a refusal.
export const clip = (text) => Promise.resolve().then(() => navigator.clipboard.writeText(text));
// The address the page was opened with.
export const asked = new URLSearchParams(location.search);
// A short message at the top of the screen, such as "Link copied".
export const say = (text) => {
  $('.toast')?.remove();
  const t = document.createElement('div');
  t.className = 'toast';
  t.role = 'status';
  t.textContent = text;
  document.body.append(t);
  setTimeout(() => t.remove(), 2600);
};
