// Marks the page as ready once its tool, if it has one, has drawn. Tests and slow phones wait for it.
import { root } from './dom.js';

// A section tab that brought the visitor back asks for their old scroll position, once the page has drawn.
let returnTo = null;
try {
  returnTo = JSON.parse(sessionStorage.getItem('tb-return'));
  sessionStorage.removeItem('tb-return');
} catch {}
export const done = () => {
  void document.body.offsetWidth;
  root.dataset.ready = '';
  if (returnTo?.url === location.pathname + location.search) {
    scrollTo({ top: returnTo.y, behavior: 'instant' });
    returnTo = null;
  }
};
