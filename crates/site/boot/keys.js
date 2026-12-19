// Keyboard shortcuts: T for the theme, ⌘K or / for search, ? for the list, and G then a letter to go to a page.
import { $ } from './dom.js';
import { actions } from './actions.js';
import { carry } from './addresses.js';

addEventListener('keydown', (e) => {
  if (
    !e.metaKey &&
    !e.ctrlKey &&
    !e.altKey &&
    !e.target.closest('input,select,textarea') &&
    e.key.toLowerCase() === 't'
  )
    actions.theme();
});
// Keyboard: ⌘K or / for search, ? for shortcuts, and G then a letter to go to a page.
let chord = 0;
addEventListener('keydown', (e) => {
  const typing = e.target.closest?.('input,select,textarea,[contenteditable]');
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault();
    return actions.search();
  }
  if (typing || e.metaKey || e.ctrlKey || e.altKey) return;
  if (e.key === '/') {
    e.preventDefault();
    return actions.search();
  }
  if (e.key === '?') {
    return $('#shortcuts')?.togglePopover();
  }
  if (chord && Date.now() - chord < 1500) {
    chord = 0;
    const to = $(`[data-chord="${e.key.toUpperCase()}"]`);
    if (to) {
      e.preventDefault();
      location.href = carry(new URL(to.dataset.to, location.href)).href;
    }
    return;
  }
  if (e.key.toLowerCase() === 'g') chord = Date.now();
});
actions.shortcuts = () => $('#shortcuts')?.showPopover();
