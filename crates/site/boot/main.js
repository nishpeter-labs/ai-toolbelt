// Everything the browser needs besides the tools themselves. The tools are Rust; these modules start the page's
// tool and handle the rest of the page. The build joins them, in this order, into one minified file
// (crates/generate/src/bundle.rs).
import { root } from './dom.js';
import './actions.js';
import { savedQuery } from './addresses.js';
import { done } from './ready.js';
import './compare.js';
import { main, parts } from './tool.js';
import './page.js';
import './lists.js';
import './exports.js';
import './search.js';
import './keys.js';
import './navigation.js';

// A page without a tool, or whose parts don't depend on the visitor, is ready now.
if (!main) delete root.dataset.wait;
if (!main && !(parts && (location.search || (parts.dataset.saved && savedQuery(parts.dataset.saved))))) done();
