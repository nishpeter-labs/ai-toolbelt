# Maintaining the site

How the site is kept right and published. To fix a single fact, [CONTRIBUTING.md](../CONTRIBUTING.md) is all you need.

## A regular update

A few times a week, or whenever a maker announces something:

1. Run `npm run fresh -- --online`. It lists what is due and compares every score with Artificial Analysis.
2. Read the makers’ own changelogs and price pages. Search engines can lag by days.
3. Edit the facts in `data/` ([where they live](#where-the-facts-live)), and add an entry to the top of `data/changelog.json`, under the upcoming ones.
4. Set `updated` in `data/dates.json` to today. Every page shows it in the footer, and the build stops if it’s older than the newest entry.
5. Run `npm run check`. Some browser tests work through examples with today's prices, to prove the arithmetic. When a price they use changes, update the example.
6. Commit to a new branch, push it and open a pull request. Merge it once `check` passes, in about five minutes. In a private copy, where Actions minutes are paid for, checks run on pull requests only, so run `npm run check` first and push a finished batch once. Vercel then publishes it within a few minutes.

No Rust is needed to change a fact: edit the JSON, and the build checks it.

## Where the facts live

Every fact is in `data/`, one small JSON file per thing. `crates/facts` reads it while building and compiles it in, so nothing is parsed in a visitor's browser.

| Path | What it holds |
|---|---|
| `data/models/` | API models: token rates, scheduled price changes, scores and effort settings. |
| `data/apps/` | Chat apps: each plan's price, what it includes, and its `allowance`, which the app finder compares. |
| `data/tools/` | Coding tools: where they work, plans and limits. |
| `data/builders/` | App builders: each plan's price and what it gives, in credits, tokens or dollars. |
| `data/agents/` | AI agents: what each costs, where it works and when it asks first. A plan named after an app must match that app's plan in `data/apps/`. |
| `data/local/models/` | Models you can run yourself, each with its downloads (`builds`). |
| `data/local/hardware/`, `data/local/tools/` | Computers and graphics cards, and the apps that run local models. |
| `data/benchmarks/tables/` | Lab benchmark tables, one file each, with the model pages they belong to. |
| `data/sources/`, `data/local/sources.json` | The pages every fact cites, by key. |
| `data/changelog.json`, `data/advice.json` | What's new, and the advice for each everyday task. |
| `data/picks.json` | Each job's shortlist and, where one leaderboard can settle it, the model we pick and why. |
| `data/boards/` | The last reading of each leaderboard. `npm run boards` writes the scores; only `margin` is set by hand. |
| `data/dates.json` | When each part was last checked. |

Each folder's `_order.json` lists its files in the order the site shows them. A new file needs a line there. Name a file after the `id` inside it, or after the model's name in `data/models/`. Every value cites a source key, and unknown values are `null`.

## When a model launches, changes or retires

Edit the data, not the pages. Lists, counts, filters, charts, the map, the sitemap, the feeds and each model's own page all follow it.

| Change | What to edit in `data/models/` | What happens by itself |
|---|---|---|
| New model | Add a file, and its name to `_order.json`. Set `verified` to today if you read its price on the maker's page. | Its page, search entry and place in every list. It can become a top model, a suggested comparison or the map's opening model (`crates/rules/src/models.rs`). |
| Model built for one job | Add an entry with `"kind": "Specialist"` and a plain `cost` sentence. Set `restricted` if only approved organisations can use it. | Its card on `/models/specialist-models`. It stays out of suggestions, the map and the calculators. |
| It replaces another | Set `superseded` on the older one. | Home's upgrade card and Compare's "new or last one" pair. |
| New price on a known day | Add a `prices` entry with a later `from`. | It switches that day, and What's new lists it. |
| Retirement | Set `retired` to the first day it's unavailable, and `superseded`. | It leaves the lists that day. Its page and old links stay. |
| New scores | Update `aa` and `efforts`. For a new index release, change `scoreVersion` in `data/dates.json`. | Plain-word ratings, the recommended effort and the worked example. |

Then:

1. Add any new source to `data/sources/` and `data/benchmarks/reading-list.json`, and an entry to `data/changelog.json`. Put lab tables in `data/benchmarks/tables/`, and name a model's main table in its `benchmarkTable`.
2. Run `npm run check`. The build refuses a half-finished change and names the file to fix: an unlisted file, an unknown lab, a missing logo, a score that disagrees with its effort settings, a table with an uneven row, a source that isn't listed, a note to ourselves left in visitor text.
3. Dates in `data/dates.json`: advance `fullReview` only after reading every API price and app plan, `local` after Local AI, `planLimits` after each app's limits page, and `evidence` only after rechecking the benchmark tables and source list.
4. When a plan changes, update its `allowance` too. Usage bands are editorial. Omit unverified capabilities and only set `monthlyReports` for an explicit monthly quota.
5. If counts changed, redraw the share images with `npm run build && npm run og`.

## Staying current

- `npm run fresh` lists what needs re-reading: reviews past their limit, changes due in the next ten days, models still waiting for a score, shortlists that suggest a replaced model, and picks to look at again. The limits are in `crates/rules/src/fresh.rs`: 7 days for leaderboards, 14 for prices, plans and coding tools, 21 for benchmark tables, and 30 for hardware and local models.
- `npm run fresh -- --online` also compares every score and benchmark cost with Artificial Analysis, names newer releases it lists, and says which price pages show different dollar amounts from last time. Read those pages, fix what changed, then run `npm run prices` to save the new amounts. It names the pages a person has to read: those that show a program nothing, and those set to `null` in `data/sources/prices.json` because their prices vary by country or visit.
- `npm run boards` reads the leaderboards. Run it before `npm run fresh`, so picks are checked against today's scores.

## The weekly review

In a private copy of this repository, `.github/workflows/weekly-check.yml` runs each Monday at 12:00 UTC, or when you press **Run workflow** under Actions. It reads that day's leaderboards, scores and price pages, then puts what it found in one issue called "Weekly review", replacing the last list. It changes nothing else: the new board readings are only used to write the list. To keep them, run `npm run boards` and commit the result. In a public repository it does nothing.

## Changing a pick

A pick changes only when someone edits `data/picks.json`. `npm run fresh` lists a **pick review** when another model:

1. leads the job's board by more than its `margin`, which is 20 points unless the board's file sets its own,
2. has been public for 7 days, or leads a second board too, and
3. has everything in the job's `mustHave`.

It also names a leader that isn't on the site yet, and a pick that has left its board. Read the board before changing anything, then update `pick`, `runnerUp`, `decided`, `why` and `source` together.

## Notes and dates

- Visitors read every note in the data, so write them in plain language.
- If a review is more than six weeks old, the pages say so beside its date.

## Correcting a fact

1. Update the fact and its source together. Use the date the fact was checked. Change the date in `data/advice.json` only for a meaningful change to the advice.
2. Search for the ID with `git grep -n`. Check the source page, affected task or model, detail page, comparison and downstream estimate. For a plan, try the free budget and the first paid option.
3. If a fact is in doubt, add the narrowest key to `HOLDS` in `crates/rules/src/review.rs`, with a short sentence for visitors. Keys include `reports/<app>/<plan>`, `plan/<app>/<plan>`, `rate/<model>`, `build/<build-id>`, `run/<run-id>`, `guide/<task>` and `shortlist/<id>`. Use a source key only when all dependent advice is affected. For example, `("plan/chatgpt/Free", "We’re checking the new file limit.")` stops a paid upgrade from winning on an uncertain free allowance. The build refuses a key that names nothing, and `npm run fresh` lists every hold until you remove it.
4. Run `npm run check` and `npm run test:smoke`. Review the built HTML, structured metadata, CSV, `dist/data` and `dist/llms-full.txt`. Keep the size limits intact.
5. After publishing through `main`, check that `https://aitoolbelt.site/revision.json` matches `dist/revision.json`, and check the same links on a phone. If the release fails, restore the previous deployment in Vercel, then fix forward.

Each task's advice, its sources and its review date are together in `data/advice.json`. Update only the entries you checked.

## Deploying

Vercel deploys this repository automatically with `scripts/vercel.sh`, which installs the C compiler and Rust, then keeps the last build's work between builds, slimmed to fit Vercel's build cache. Its log says how long each step took. Merging into `main` publishes to `https://aitoolbelt.site`, and any other branch gets a private preview. GitHub protects `main`: every change needs a pull request whose `check` has passed, with no exceptions. The rule is in the repository's settings, under Rules. `dist/` is never committed.

The version number lives in `Cargo.toml` only. A release gets an entry in `data/changelog.json` and, once it's live, a tag such as `v1.0.0` on its commit.

Prices and retirements switch on the right day in the browser. The public feeds, `llms.txt` and search descriptions are written at build time, so they catch up at the next publish.

## Lessons that still apply

- A selector list in `:is()` takes the weight of its heaviest member, so one class in it can override a page’s own styles. Use `:where()` for site-wide defaults.
- `tabular-nums` also widens hyphens. Use it on columns of figures, never on names.
- A marker that only shows a position is a needle. Round ones look like handles to drag.
- Bars for cost use a straight scale.
- Columns that stay in place beside a form only do so when the whole column fits the screen. Otherwise Tab can reach a field below the bottom edge.
- `scroll-padding` on the page also moves links in the header. Clear the header with `scroll-margin` on what's in the page.
- A page that shows something different for the settings in its address keeps those parts unseen until its tool draws them, or the page jumps. The page's inline script marks it before the first paint.
- wasm-bindgen renames a Rust function called `export` to `_export`, a reserved word in JavaScript.
- Safari ignores blur inside an inline drawing, so shaded drawings are image files (`npm run art`).
- Generated files must not depend on today’s date, or a scheduled retirement fails the build on the day.
- GitHub tests on Linux. Run the suite with a Linux user agent too when you change the header, the search hint or `/local/setup`.
- Not yet tested: physical phones, VoiceOver, native browser zoom and Windows high-contrast mode.
