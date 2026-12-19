# How it fits together

What each folder does. [Building websites in Rust](RUST-GUIDE.md) explains why it's built this way.

| Path | Role |
|---|---|
| `crates/shapes` | What each fact looks like. The same types read the JSON while building and become constants in the site. |
| `crates/facts` | Reads `data/`, checks it (`checks.rs`) and compiles it in. A mistake stops the build and names the file. |
| `crates/rules` | The decisions, as plain tested Rust: which plan fits (`apps.rs`), what a workload costs (`cost.rs`), which models to suggest (`models.rs`), whether a model fits a computer (`local.rs`), price changes (`prices.rs`), facts on hold (`review.rs`) and the review list (`fresh.rs`). |
| `crates/site` | Every page, written with [maud](https://maud.lambda.xyz). `frame.rs` is the shared page. `boot/` holds the one small loader every page gets, as modules with one job each (`main.js` lists them in order); the build joins and minifies them into one file (`crates/generate/src/bundle.rs`). |
| `crates/tools/*` | One WebAssembly tool per interactive page. Each keeps the visitor's choices and redraws with the same `site` code that wrote the page. |
| `crates/generate` | Writes `dist/`: pages (`pages.rs`, in site-map order), tools (`tools.rs`), styles (`css.rs`), fingerprinted assets, feeds, search index and download files. Code, tools and drawings are written already packed with Brotli (`files.rs`), about a fifth smaller than Vercel packs them, and `vercel.json` says so. `minify.rs` shrinks styles with [Lightning CSS](https://lightningcss.dev) and scripts with [Oxc](https://oxc.rs), both Rust, for the browsers it names, and stops the build on anything they can't read. Its `checks.rs` refuses a missing logo, a broken table link, an unknown hold, an id used twice on a page or a file a page names that the build didn't write, and `styles.rs` a page that draws something whose stylesheet it doesn't load. |
| `crates/tasks` | The jobs around the site: the local preview server, size limits, the review list, icons, the computer drawings and the line-width check. |
| `styles/` | `atelier.css` holds the shared design system for both themes and is inlined in every page: text sizes (`--t1` to `--t8`), stacking layers (`--z-…`), the longest comfortable line (`--measure`) and how big screens grow (`--grow`). `media.css` names the widths where layouts change (`--phone`, `--tablet`, `--laptop`, `--desktop`, `--big-up` and their `-up` forms); use those names, never a width in pixels. Rules win by being specific, not by `!important`, which is kept for reduced motion, printing and `[hidden]`. Each other file belongs to one page or graphic and loads only there. Four materials separate areas by tone and depth: stone, white, jade and carbon. Use at most one carbon panel on a page, and lines only between rows. |
| `art/` | The five computer drawings (drawn by `npm run art`; image files because Safari ignores blur inside an inline drawing) and the app logos (`logos.json`). The build publishes the drawings under fingerprinted names that `crates/site/build.rs` works out, so browsers keep them for a year. |
| `public/` | Files served as they are: icons, share images and the Local AI brand marks. |
| `scripts/` | `og.mjs` (the share images, drawn in a real browser by Playwright), `fonts.py` (the small copies of the two fonts in `styles/fonts/`) and `vercel.sh` (Vercel's build). Everything else is Rust. |
| `docs/` | [Building websites in Rust](RUST-GUIDE.md), with a `starter/` to copy; [maintaining the site](MAINTAINING.md); and this page. |
| `vercel.json` | Clean URLs, redirects, caching, content types and security headers. The build stops if its script fingerprint doesn't match the page's one inline script. |

The canonical address is `https://aitoolbelt.site` (`SITE` in `crates/site/src/frame.rs`). `vercel.json` permanently redirects `ai-toolbelt-app.vercel.app` there, and Vercel's Domains settings redirect `www.aitoolbelt.site`.
