// Starts the page's tool, passes it each change, and puts the HTML it returns on the page.
const at = document.querySelector('#tool');
const tool = import('/dinner.js').then(async (m) => {
  await m.default({ module_or_path: '/dinner_bg.wasm' });
  return m;
});

// Makes `now` match `next`, touching only what differs, so focus and typing survive a redraw.
const patch = (now, next) => {
  const wanted = [...next.childNodes];
  for (const [i, want] of wanted.entries()) {
    const have = now.childNodes[i];
    if (!have) now.append(want);
    else if (have.nodeName !== want.nodeName) have.replaceWith(want);
    else if (have.nodeType !== Node.ELEMENT_NODE) {
      if (have.data !== want.data) have.data = want.data;
    } else {
      for (const { name } of [...have.attributes]) if (!want.hasAttribute(name)) have.removeAttribute(name);
      for (const { name, value } of want.attributes)
        if (have.getAttribute(name) !== value) have.setAttribute(name, value);
      patch(have, want);
    }
  }
  while (now.childNodes.length > wanted.length) now.lastChild.remove();
};

const show = (m, html) => {
  const next = document.createElement('template');
  next.innerHTML = html;
  patch(at, next.content);
  history.replaceState(null, '', m.address());
};

if (location.search) tool.then((m) => show(m, m.open(location.search)));
at.addEventListener('click', async (e) => {
  const key = e.target.closest('[data-set]')?.dataset.set;
  if (!key) return;
  const m = await tool;
  show(m, m.change(key));
});
