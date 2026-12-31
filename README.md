# AI Toolbelt

[![Checks](https://github.com/nishpeter-labs/ai-toolbelt/actions/workflows/ci.yml/badge.svg)](https://github.com/nishpeter-labs/ai-toolbelt/actions/workflows/ci.yml)

**[aitoolbelt.site](https://aitoolbelt.site)** helps you choose an AI app, compare AI models, and find out what runs on your own computer. It's free, with no ads, accounts, cookies or tracking, and nobody can pay to be listed.

[![AI Toolbelt: which AI should you use?](public/og.png)](https://aitoolbelt.site)

| You want to | Start at |
|---|---|
| Pick an app, such as ChatGPT or Claude, for what you do and what you'll pay | [Find an app](https://aitoolbelt.site/find) |
| Compare models you can build with, by price and independent score | [Models](https://aitoolbelt.site/models) |
| Code with AI, or build an app without code | [AI for coding](https://aitoolbelt.site/coding) |
| Hand tasks to an AI agent | [AI agents](https://aitoolbelt.site/agents) |
| Make images or video, or work with voice | [Images, video and voice](https://aitoolbelt.site/make) |
| Work out what a project would cost to run | [Calculator](https://aitoolbelt.site/cost) |
| Run AI on your own computer | [Local AI](https://aitoolbelt.site/local) |
| See where every number comes from | [Sources](https://aitoolbelt.site/sources) and [How it works](https://aitoolbelt.site/methods) |

## Help keep it right

Prices and limits change every week. If something is wrong, [tell us](https://github.com/nishpeter-labs/ai-toolbelt/issues/new/choose), or [fix it yourself in five minutes](CONTRIBUTING.md). Every fact is in a small text file in [`data/`](data/), so you don't need to know Rust.

## How it's built

The site is written in Rust. A program reads the facts in `data/`, checks them, and writes every page as a finished file. The few pages you interact with also load a small WebAssembly tool, compiled from the same Rust that wrote the page, so the two can't disagree.

- [**Building websites in Rust**](docs/RUST-GUIDE.md): what this project taught us, with measured sizes and a [starter site](docs/starter/) to copy.
- [**How it fits together**](docs/ARCHITECTURE.md): what each folder does.
- [**Maintaining the site**](docs/MAINTAINING.md): the regular update, model launches and publishing.

## Run it yourself

You need [Rust](https://rustup.rs), which installs the right version by itself, and [Node.js 26](https://nodejs.org) for the fonts and browser tests.

```bash
npm ci
npm run dev
```

This builds the site and serves it at `http://127.0.0.1:4174/`, as its host would.

| Command | What it does |
|---|---|
| `npm run build` | Checks every fact in `data/`, writes every page, the interactive tools, `sitemap.xml`, `robots.txt`, `llms.txt`, `llms-full.txt` and `/data/{models,benchmarks,sources}.json` into `dist/`. |
| `npm run preview` | Serves `dist/` at `http://127.0.0.1:4174/` like Vercel: clean URLs, redirects, Brotli, the real security headers and real 404s. |
| `npm run fresh` | Lists data that needs re-reading. Add `-- --online` to compare scores with Artificial Analysis. |
| `npm run boards` | Reads the leaderboards behind each pick into `data/boards/`. |
| `npm run prices` | Saves the dollar amounts on each price page, so the next `fresh` can say which pages changed. |
| `npm run budget` | Fails if any page's HTML, CSS or up-front code (the loader and its tool) is over its size limit (`crates/tasks/src/budget.rs`). |
| `npm run lint` | Fails on Rust that isn't formatted (`rustfmt.toml`), on any Clippy warning (pedantic, with the exceptions in `Cargo.toml`), on a Rust line over 120 characters, and on JavaScript, TypeScript or CSS that [Biome](https://biomejs.dev) flags (`biome.jsonc`). `npx biome check --write` formats the loader and tests. |
| `npm run icons` | Rewrites `crates/site/src/icon.rs` and `logo.rs` after you use a new `Icon::` name or add a logo to `art/logos.json`. |
| `npm run art` | Redraws the five computers in `art/`. |
| `cargo test --workspace` | The rules' own tests: picks, ties, holds, prices, fits, the review list and the build's data checks. |
| `npm run starter` | Checks, tests and builds the small site in `docs/starter/` that the Rust guide teaches from. |
| `npm test` | Chromium against the built site on desktop and phone, in both themes: journeys, layout, contrast, accessibility (with Axe), graphics, controls, metadata, exports and saved work. Install Chromium once with `npx playwright install chromium`. |
| `npm run test:smoke` | Key journeys in mobile WebKit and desktop Firefox. Install them once with `npx playwright install webkit firefox`. |
| `npm run check` | `lint`, `build`, `budget`, Rust's tests, `starter` and `npm test`. GitHub runs the same on every push to `main` and every pull request. |

The browser tests check pages against the facts in `data/` (`tests/facts.ts`) and the rules' own answers (`tests/rules.ts`, which runs `crates/rules/examples/for_tests.rs`), so a page and the rules can't quietly disagree.

## Licence

- **Code:** [MIT](LICENSE).
- **Data:** [CC BY 4.0](DATA-LICENSE.md). Credit AI Toolbelt and keep the source links.
- **Not ours to license:** scores from [Artificial Analysis](https://artificialanalysis.ai), and product names and logos, which belong to their owners. [Work by others](THIRD-PARTY.md) lists the icons and fonts.
