# Contributing

Thanks for helping. The most useful thing you can do is fix a wrong fact, and you don't need to know Rust.

## Tell us about a mistake

Every page has a **Report a mistake** link. It opens a short form with the page's address filled in. Add what's wrong and a link that shows the right answer.

## Fix a price in five minutes

Every fact is in a small text file in [`data/`](data/). You can change one in your browser, without installing anything:

1. Open the file. Claude Haiku 5.5, for example, is [`data/models/claude-haiku-5-5.json`](data/models/claude-haiku-5-5.json).
2. Press the pencil. GitHub makes your own copy to work in.
3. Change the value. If you checked an API model's price on its maker's page, also set `"verified"` to today, such as `"2026-12-19"`.
4. Press **Commit changes**, then **Propose changes**, and open the pull request.
5. In the description, link to the page that shows the new value.

GitHub then builds the whole site with your change. If something doesn't fit, the check fails and names the file and the field.

A few browser tests work through an example with today's prices. If yours makes one of those fail, leave it. We'll update the example before merging.

| To change | Edit |
|---|---|
| A chat app's plans, prices or limits | `data/apps/` |
| An API model's price, scores or details | `data/models/` |
| A coding tool | `data/tools/` |
| A model you can run yourself | `data/local/models/` |
| A computer or graphics card | `data/local/hardware/` |
| An app that runs local models | `data/local/tools/` |
| A lab's benchmark table | `data/benchmarks/tables/` |
| What's new | `data/changelog.json` |

To add something new, copy a similar file, rename it, and add its name to the folder's `_order.json`. [Maintaining the site](docs/MAINTAINING.md) explains the bigger changes, such as a model launch.

## What makes a fact ready

- **It has a source**, and the source is the maker's own page whenever there is one. News articles and social posts aren't enough for a price.
- **If you can't confirm it, use `null`.** The site then says "Not stated", which is better than a guess.
- **Text is plain and short.** Visitors read it as you write it.
- **Nobody can pay to be listed or ranked.** If you work for a company on the site, corrections are welcome. Say so in the pull request.

## Change the site itself

You need [Rust](https://rustup.rs) and [Node.js 26](https://nodejs.org).

```bash
npm ci
npx playwright install chromium
npm run dev
```

That builds the site and serves it at `http://127.0.0.1:4174/`.

- **New to the code?** [Building websites in Rust](docs/RUST-GUIDE.md) explains the approach, and [How it fits together](docs/ARCHITECTURE.md) says what each folder does.
- **Planning something big?** Open an issue first, so you don't spend time on something that won't fit.
- **Before you open a pull request,** run `npm run check`. It formats nothing for you, but tells you what to fix. `cargo fmt --all` and `npx biome check --write` do the formatting.
- **If you change how something looks,** add a screenshot, in light and dark, on a phone and a computer.

By contributing, you agree to share your code under the [MIT licence](LICENSE) and your data under [CC BY 4.0](DATA-LICENSE.md).
