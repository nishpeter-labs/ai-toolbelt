# Building websites in Rust

This is what building AI Toolbelt taught us about making websites in Rust, written so the next site can start from it. Every number was measured on this project, and every pattern links to the code that uses it.

To start building now, copy [`starter/`](starter/), a complete small site that follows this guide.

1. [The approach](#the-approach)
2. [When Rust is the right choice](#when-rust-is-the-right-choice)
3. [Start with the starter](#start-with-the-starter)
4. [The patterns](#the-patterns)
5. [Keep the browser's copy small](#keep-the-browsers-copy-small)
6. [Make the first view fast](#make-the-first-view-fast)
7. [Let the build catch mistakes](#let-the-build-catch-mistakes)
8. [Publish on Vercel](#publish-on-vercel)
9. [Traps we hit](#traps-we-hit)
10. [Learn Rust in this order](#learn-rust-in-this-order)
11. [Checklist for the next site](#checklist-for-the-next-site)

## The approach

A Rust program runs once, before you publish, and writes every page as a finished HTML file. Any host can serve those files, with no server of your own to run.

Most pages need nothing more. A page you interact with, such as a calculator, also downloads a small **tool**: Rust compiled to WebAssembly, a compact format that browsers run directly. The tool uses the same Rust functions that wrote the page, so when a visitor changes something, the new answer comes from the same code as the first one.

```
data/*.json ──► facts ──► rules ──► site ──┬──► generate ──► dist/   finished pages
 what's true    checked   decisions  HTML  └──► tools ─────► dist/   redraws in the browser
```

A small JavaScript loader connects the two. It tells the tool what the visitor did and puts the returned HTML on the page. WebAssembly can't touch the page without some JavaScript, so a little is unavoidable.

## When Rust is the right choice

**What it gave us.** These compare the old TypeScript and React site with the Rust one, across 24 kinds of page on a slowed-down phone:

| | Before | Rust |
|---|---|---|
| Main content appears | 0.72 s | 0.39 s |
| Code sent, typical page | 74 KB | 30 KB |
| Memory used | 4.0 MB | 1.0 MB |
| Longest freeze | 98 ms | 0 ms |

**Why it's faster.** Mostly because it sends less code, not because Rust runs quickly. You'd get much of the gain from finished pages and small scripts in any language. Rust's own contribution is that the rules, the pages and the tools are one codebase, and the compiler refuses many mistakes before they can ship.

**What it didn't improve.** Pages with a tool take about as long to become usable as before (1.16 s against 1.12 s), because WebAssembly has to download first. Compare, opened from a shared link, is 0.13 s slower than it was.

**Choose Rust when** the site is mostly pages to read, with some real calculation or comparison, and correct facts matter.

**Choose something else when:**

- people who don't code need to edit pages directly, without a content system;
- the site is mostly logins, live data or other companies' widgets;
- it has to be finished this week by people new to Rust;
- it's a handful of plain pages. Plain HTML is faster to make and just as fast to load.

**What it costs you.** You wait for the compiler: a rebuild here takes 8 to 14 seconds, and a first build about 30. Fewer people can contribute page code, which is one reason our facts live in JSON that anyone can edit.

## Start with the starter

[`starter/`](starter/) is a one-page site: a dinner calculator with two buttons. It has about 250 lines, including its tests and preview server. Copy the folder, then run:

```bash
cargo run -p generate -- preview
```

Open the address it prints. Press **More**, and the price and the page's address both change. Reload, and your choice is still there.

| File | What it does |
|---|---|
| [`site/src/lib.rs`](starter/site/src/lib.rs) | The page: what the visitor chose (`Dinner`), the part that changes (`view`) and the whole page (`page`), with tests. |
| [`dinner/src/lib.rs`](starter/dinner/src/lib.rs) | The tool: three functions the browser can call, `open`, `change` and `address`. |
| [`generate/src/main.rs`](starter/generate/src/main.rs) | The build: compiles the tool and writes the site to `dist/`. |
| [`generate/src/loader.js`](starter/generate/src/loader.js) | The JavaScript that connects buttons to the tool. |
| [`generate/src/preview.rs`](starter/generate/src/preview.rs) | A preview server for your own computer. |

Follow one press of **More** through the code:

1. The button has `data-set="more"`. The loader sees the press and calls `change("more")`.
2. The tool updates its `Dinner` and returns `view(dinner)` as HTML.
3. The loader changes only the parts of the page that differ, then updates the address.

Everything after this section makes that loop bigger, safer or smaller. GitHub builds and tests the starter on every change, so it keeps working.

## The patterns

### 1. One function draws the part that changes

The build calls `view` to write the page. The tool calls the same `view` to redraw it. They can't disagree, because there's only one of them.

This is the heart of our calculator's tool ([`crates/tools/cost/src/lib.rs`](../crates/tools/cost/src/lib.rs)):

```rust
thread_local! { static NOW: RefCell<(Cost, bool)> = RefCell::new((Cost::read(""), false)) }

#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    NOW.with_borrow_mut(|c| {
        c.1 = c.0.change(key, value);
        view(&c.0).into_string()
    })
}
```

The tool holds the visitor's choices and nothing else. The calculating and drawing are in ordinary Rust that you can test without a browser.

### 2. Choices live in the address

Each tool has a type for what the visitor chose, with three jobs: read it from an address, change it, and write it back. That makes every state a link someone can share, and Back and Reload work without extra code.

Read addresses forgivingly. People edit them, old links outlive your options, and a broken value should open a sensible page, not an error. In the starter, `?people=lots` opens dinner for two.

### 3. Facts are data, compiled in

Facts live in [`data/`](../data/) as small JSON files. While compiling, a build script ([`crates/facts/build.rs`](../crates/facts/build.rs)) reads them, checks them and writes them out as Rust constants. The browser never reads or checks JSON, and a price can be corrected by someone who has never seen Rust.

The trick is that each type describes itself as Rust code. Print a fact with `{:?}` and you get the Rust that recreates it ([`crates/shapes/src/lib.rs`](../crates/shapes/src/lib.rs)):

```rust
impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Text({:?})", self.0)
    }
}
```

so writing a whole list into the program takes one line:

```rust
self.out += &format!("pub static {name}: &[{kind}] = &{items:?};\n");
```

The JSON reader sits behind a Cargo feature called `load`, which only the build script turns on. None of it reaches the browser.

### 4. Plain HTML and CSS first

Before writing a tool, check whether the browser already does the job. Home answers four tasks at three levels of use with no tool at all. All 12 answers are already in the page, radio buttons pick one, and CSS `:has()` shows it. Menus and definitions use the built-in `popover`, and folding sections use `<details>`.

### 5. Change the page, don't replace it

Swapping in new HTML with `innerHTML` throws away what the visitor was doing: keyboard focus, half-typed text, open sections. Compare the old and new HTML and change only what differs. The starter's `patch` is 17 lines. The full version ([`crates/site/boot/dom.js`](../crates/site/boot/dom.js)) also keeps rows matched when a list is reordered.

### 6. One tool per page

We first built a single tool shared by several pages. By the time it did three jobs it weighed 207 KB, and every page paid for all of them. Now each page has its own, and shared code simply gets compiled into each.

### 7. Keep JavaScript to one small loader

Everything that isn't a tool, such as search, menus, saving and shortcuts, is one loader of about 10 KB compressed. It's split into modules by job ([`crates/site/boot/`](../crates/site/boot/)), and the build joins and shrinks them.

## Keep the browser's copy small

Size is the main thing to watch, because a visitor downloads the whole tool before the first change. With every setting below, our calculator is 68.3 KB, compressed with gzip. This is what it grows to when one of them is missing:

| Setting | Size without it |
|---|---|
| `opt-level = "z"` | 89.5 KB with the usual `3`, or 74.7 KB with `"s"` |
| `lto = true` | 74.4 KB |
| `wasm-opt -Oz` afterwards | 73.5 KB |
| `codegen-units = 1` | 70.1 KB |

The starter's `Cargo.toml` has all but `wasm-opt`, which comes from npm's `binaryen`. [`tools.rs`](../crates/generate/src/tools.rs) shows how the build runs it.

**Some everyday Rust is surprisingly heavy.** This is what one use of each adds to a small tool, compressed:

| Convenience | Adds | What we use instead |
|---|---|---|
| `text.parse::<f64>()` | 16.9 KB | `parse_number`, for plain decimals |
| `format!("{price:.2}")` | 10.0 KB | `fixed` and `money`, which round and join digits |
| `text.to_lowercase()` | 8.7 KB | `to_ascii_lowercase()`, when the text is plain English |
| `list.sort_by(…)` | 2.2 KB | `rules::sort`, a simple sort for short lists |
| `BTreeMap` | 2.1 KB | a sorted list and a search |
| `HashMap` | 1.6 KB | the same |
| `format!("{n} people")` | 0.8 KB | `say!`, or `[a, b].concat()` |

You mostly pay once per tool, however often you use it, so a tool that truly needs one can have it. The replacements are in [`words.rs`](../crates/rules/src/words.rs) and [`lib.rs`](../crates/rules/src/lib.rs) in `crates/rules`. Use the ordinary versions freely in the build program, where size doesn't matter.

**Carry only the facts you show.** Two tools linked to three sources between them and carried a list of 230. Looking those addresses up with a `const fn` while compiling leaves the list out, which saved 12% ([`facts`](../crates/facts/src/lib.rs)).

**Look things up where they're used.** Every tool used to carry all 49 icons, because one shared function could return any of them. Marking the lookup `#[inline(always)]` let the compiler see which icon each call wanted and drop the rest, saving 1.8 to 5.3 KB a tool ([`bits.rs`](../crates/site/src/bits.rs)).

**Weigh frameworks before choosing one.** We built the same counter button two ways. With Leptos it came to 68.5 KB compressed, and with plain functions 8.2 KB. Leptos suits apps that are interactive throughout. For pages with one interactive part, it cost more than the part itself.

**Set limits, and fail when they're broken.** [`budget.rs`](../crates/tasks/src/budget.rs) adds up what each page downloads and fails if any page is over. Size creeps up a little at a time, and nobody notices without a limit.

## Make the first view fast

- **Put the styles in the page.** Each page carries only the styles it needs, so there's no second request before it can draw.
- **Show the real answer in the HTML.** A plain address never waits for the tool. Only an address with settings does.
- **Hide what's about to change.** When an address has settings, the ready-made answer would show for a moment and then jump. A tiny script in the page's head marks it as waiting before the first paint ([`theme.js`](../crates/site/theme.js)).
- **Cut fonts down to what you draw.** Ours were half of every page. Keeping only the letters and weights the site uses took them from 88 KB to 43 KB, with no visible change ([`fonts.py`](../scripts/fonts.py)). The full files stay behind them for any letter left out.
- **Pack files yourself.** Hosts compress as they send, so they do it quickly rather than well. Packing our tools with Brotli at full strength while building made them about 17% smaller ([`files.rs`](../crates/generate/src/files.rs)).
- **Fetch the next page early.** Pointing at a link or touching it starts loading its page, so in Chrome a click shows it almost at once ([`navigation.js`](../crates/site/boot/navigation.js), [`ahead.json`](../public/ahead.json)). Test it with an `Age` header: Vercel's pages arrive already older than their `max-age`.
- **Ask for the tool early** with `<link rel="preload">`, ahead of the fonts ([`frame.rs`](../crates/site/src/frame.rs)).
- **Name files after their contents**, such as `cost-3fa9….wasm`. A browser can keep one for a year, because any change gives it a new name.
- **Pass today's date in.** Prices that change on a set day are worked out twice: by the build, and by the visitor's browser. If the two dates differ, the tool redraws the page.

**Measure honestly.** Compare the same pages on the same day, on a slowed-down phone, three times each, and keep the middle result. Test the second visit too, and how long a tap takes to respond. Then test the live site, because your host compresses files differently from your own computer.

## Let the build catch mistakes

This was the best part of moving to Rust. When something breaks, teach the build to refuse it, so it can't come back.

| Check | What it stops |
|---|---|
| Types, read from JSON with unknown fields refused | A typo in a fact. The message names the file and the field. |
| [`facts/checks.rs`](../crates/facts/checks.rs) | Facts that contradict each other, such as a source that doesn't exist |
| [`generate/src/checks.rs`](../crates/generate/src/checks.rs) | An id used twice on a page, a file that isn't there, or data that links to a missing page |
| [`generate/src/styles.rs`](../crates/generate/src/styles.rs) | A page that draws something whose stylesheet it doesn't load |
| [`generate/src/minify.rs`](../crates/generate/src/minify.rs) | CSS or JavaScript that doesn't parse |
| [`tasks/src/budget.rs`](../crates/tasks/src/budget.rs) | A page that got too heavy |

A good check names the file to open and says what to do, such as `add a colour for "Mistral" to lab_color in crates/rules/src/models.rs`.

**Turn on the strict lints from day one.** Clippy is Rust's adviser on style and mistakes. Our [`Cargo.toml`](../Cargo.toml) turns on its `pedantic` set, forbids `unsafe` code, and gives a reason beside every rule we switch off. On a new project this is easy. Later, you face every old warning at once.

**Test each layer where it's cheapest:**

1. **Rules:** ordinary Rust tests, which finish in milliseconds.
2. **Pages:** the build's own checks, on every page, every time.
3. **Journeys:** Playwright, which uses the finished site in a real browser. Serve it exactly as your host will, with the same security headers, or you'll only find header problems once you're live.

**When you change how something is built, compare the output.** If a change shouldn't be visible, build the site before and after and compare every file. If styles changed, compare screenshots and every element's computed styles, because screenshots miss hover and scroll effects. That's how we caught the header losing its blur.

## Publish on Vercel

Vercel doesn't come with Rust, but its free plan can build it. [`scripts/vercel.sh`](../scripts/vercel.sh) installs a C compiler and the Rust version named in `rust-toolchain.toml`, then builds.

- **Keep the compiled work between builds.** Point `CARGO_TARGET_DIR` inside `.vercel/cache`, and leave out debug information so it stays small enough to keep. A build went from 146 seconds to about 90.
- **Pin everything.** `rust-toolchain.toml` fixes the Rust version, and `Cargo.lock` every library. Commit both.
- **Set a strict security policy** ([`vercel.json`](../vercel.json)). WebAssembly needs `'wasm-unsafe-eval'` in `script-src`. Despite the name, it allows compiled WebAssembly and not JavaScript's `eval`. Our policy also requires Trusted Types, so only one function in the loader can turn text into HTML.
- **Let maud escape text.** It makes everything you insert safe by default. Only skip that for markup you wrote yourself.

## Traps we hit

| Trap | What to do |
|---|---|
| `wasm-bindgen` and `wasm-bindgen-cli-support` must match exactly. | Pin both with `=`, and update them together. |
| When the build uses `wasm-bindgen` as a library, its JavaScript doesn't know where the compiled file is. | Pass it: `m.default({ module_or_path: '/dinner_bg.wasm' })`. |
| A Rust function named `export` becomes `_export` in JavaScript. | Avoid JavaScript's reserved words as names. |
| The build uses today's date in UTC, and the browser uses local time. | Let the build take a `TODAY` setting, and use the local date in tests. |
| The same code compiles to a slightly different file on a Mac and on Linux. | Compare a live site with your own build by content, setting aside tool file names. |
| Lightning CSS drops `backdrop-filter` if you also write its `-webkit-` copy after it. | Write only the standard property. It adds the prefixes. |
| rustfmt doesn't format what's inside `html! { }`. | Agree on a layout by hand, and check line length separately ([`lines.rs`](../crates/tasks/src/lines.rs)). |
| The old Python that Apple's developer tools install has a built-in web server, but in our tests it never answered Safari's engine or Firefox. | Use the starter's preview. |
| `strip = true` in the browser profile hides which features the code needs. | Leave it out, and let `wasm-opt` strip. |

More lessons, mostly about design and browsers, are in [Maintaining the site](MAINTAINING.md#lessons-that-still-apply).

## Learn Rust in this order

You don't need all of Rust to build a site like this. These are the ideas it uses, in the order you'll meet them. Read about each one, then find it in the code.

| Idea | In a sentence | See it in |
|---|---|---|
| Structs and enums | A struct groups values. An enum is one of a fixed set, and `match` makes you handle every one. | `Dinner` in the [starter](starter/site/src/lib.rs) |
| `Option` and `Result` | "Maybe nothing" and "maybe an error" are ordinary values, so you can't forget to handle them. | `Dinner::read` in the [starter](starter/site/src/lib.rs) |
| Borrowing | `&` lends a value, `&mut` lends it to be changed, and only one change can happen at a time. | `change(&mut self, …)` in the [starter](starter/site/src/lib.rs) |
| `&str` and `String` | Text you're reading, and text you own and can add to. | [`words.rs`](../crates/rules/src/words.rs) |
| Iterators and closures | Chains such as `.filter(…).map(…)` replace most loops, at no extra cost. | [`prices.rs`](../crates/rules/src/prices.rs) |
| Tests | Functions marked `#[test]`, next to the code they check. | The end of the [starter](starter/site/src/lib.rs) |
| Crates and workspaces | Separate packages keep page code away from the rules, and browser code away from the build. | [`Cargo.toml`](../Cargo.toml) |
| Traits | Shared abilities that types can have. `Debug` means "can be printed with `{:?}`". | [`shapes`](../crates/shapes/src/lib.rs) |
| Generics | One function that works for many types. | `sort` in [`rules`](../crates/rules/src/lib.rs) |
| Macros | Code that writes code. `html!` turns a template into Rust while compiling. | `say!` in [`rules`](../crates/rules/src/lib.rs) |
| Build scripts | A `build.rs` runs before its crate compiles, and can write code for it. | [`facts/build.rs`](../crates/facts/build.rs) |
| `RefCell` | Lets one shared value change safely, checked while running. Tools keep their state in one. | The [starter's tool](starter/dinner/src/lib.rs) |

**Practise on the starter.** Each of these adds one idea:

1. Add a price for each person that the visitor can pick. It needs a second field in `Dinner`, the address and `change`.
2. Make the menu an enum with three options, and let `match` set the price.
3. Move the prices into a JSON file, and read it in a build script.
4. Add a second page with its own tool.
5. Make the build fail when a price is missing, with a message that names the file.

**Good places to learn:** [The Rust Programming Language](https://doc.rust-lang.org/book/) (chapters 1 to 15 cover everything here except macros and build scripts), [Rustlings](https://rustlings.rust-lang.org) for short exercises, the [maud guide](https://maud.lambda.xyz), the [wasm-bindgen guide](https://wasm-bindgen.github.io/wasm-bindgen/), and [min-sized-rust](https://github.com/johnthagen/min-sized-rust) for size.

## Checklist for the next site

**Before any code**

- [ ] Write down what must be equal or better than today, with numbers: size, first view, time to respond.
- [ ] List the pages. Mark which need a tool, and which only need HTML and CSS.

**First day**

- [ ] Copy `docs/starter/` and get it running.
- [ ] Put the facts in JSON, with types that refuse unknown fields.
- [ ] Run formatting, Clippy and the tests on every push.
- [ ] Publish a private preview, so you know your host can build it.

**As it grows**

- [ ] Write the rules as plain functions with tests, then the page, then the tool.
- [ ] Build one page of each kind and measure it before building the rest.
- [ ] Set size limits just above today's sizes.
- [ ] Each time something breaks, add a check that stops it.

**Before going live**

- [ ] Try every page on a phone and a desktop, light and dark, in Chrome, Safari and Firefox.
- [ ] Use it with only a keyboard.
- [ ] Open shared links, broken links and old links.
- [ ] Compare the live files with your own build.
- [ ] Keep the previous version ready to restore.

## Keeping this guide true

Sizes were measured on 19 December 2026 with Rust 1.96.0, in KB of 1,000 bytes. The speed table comes from the audit for version 1.0. The Leptos comparison used Leptos 0.8 and Brotli compression. Sizes change with each compiler version, so measure again before relying on a small difference.

A test checks that every file this guide links to exists ([`crates/tasks/tests/docs.rs`](../crates/tasks/tests/docs.rs)).
