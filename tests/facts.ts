import { readFileSync } from 'node:fs';

/** The facts in data/, read as they are, so tests know what the pages should show without the site's code. */
const read = (file: string) => JSON.parse(readFileSync(new URL(`../data/${file}`, import.meta.url), 'utf8'));
const folder = (dir: string) => (read(`${dir}/_order.json`) as string[]).map((f) => read(`${dir}/${f}.json`));

// biome-ignore lint/suspicious/noExplicitAny: facts as data/ has them; the Rust build checks their shape.
type Fact = Record<string, any>;
export const DATES: Fact = read('dates.json');
export const CHECKED: string = DATES.updated;
export const LAST_FULL_REVIEW: string = DATES.fullReview;
export const SCORE_VERSION: string = DATES.scoreVersion;
const today = new Date().toISOString().slice(0, 10);
/** The day the site counts from: today, or the data's own date when that's later. */
export const ANCHOR = today < CHECKED ? CHECKED : today;

export const MODELS: Fact[] = folder('models');
export const MODELS_BY_ID = new Map(MODELS.map((m) => [m.id as string, m]));
export const isRetired = (m: Fact, on = ANCHOR) => !!m.retired && m.retired <= on;
export const ACTIVE_MODELS = MODELS.filter((m) => !isRetired(m));
export const APPS: Fact[] = folder('apps');
export const BUILDERS: Fact[] = folder('builders');
export const AGENTS: Fact[] = folder('agents');
export const TOOLS: Fact[] = folder('tools');
export const PICKS: Fact[] = read('picks.json');
export const BOARDS: Fact[] = folder('boards');
export const JOBS: Fact[] = read('jobs.json');
export const CHANGELOG: Fact[] = read('changelog.json');
/** A job with a shortlist has a page. */
export const SHORTLISTS: Fact[] = (read('picks.json') as Fact[])
  .filter((p) => p.models)
  .map((p) => ({ ...p, id: p.job, name: p.label }));
export const GLOSSARY: Fact[] = read('glossary.json');
export const LOCAL_MODELS: Fact[] = folder('local/models');
export const HARDWARE: Fact[] = folder('local/hardware');
export const BENCHMARK_TABLES: Fact[] = folder('benchmarks/tables');
export const BENCHMARK_CONFLICTS: Fact[] = read('benchmarks/conflicts.json');
export const READING_LIST: Fact[] = read('benchmarks/reading-list.json');

export const SPEC_PATH = '/models/specialist-models';
export const slug = (name: string) =>
  name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');
export const modelPath = (m: Fact) => (m.kind === 'Specialist' ? `${SPEC_PATH}#${m.id}` : `/models/${slug(m.name)}`);
/** "1 Jan 2027", or as the options say. */
export const dateLabel = (
  iso: string,
  opt: Intl.DateTimeFormatOptions = { day: 'numeric', month: 'short', year: 'numeric' },
) => new Date(`${iso}T12:00:00`).toLocaleDateString('en-GB', opt);
