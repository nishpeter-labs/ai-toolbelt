import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

/**
 * The rules' answers, from the Rust that builds the site (crates/rules/examples/for_tests.rs), so a page and the
 * rules can't quietly disagree. Cargo builds it the first time; after that it runs in a fraction of a second.
 */
type Row = { app: string; name: string; plan: string; price: number };
type Picks = {
  fit: Row[];
  close: Row[];
  start: { app: string; why: string } | null;
  equals: { apps: string[]; why: string } | null;
};
export const RULES: {
  today: string;
  /** Each task at a $0 budget, and writing with file uploads. */
  free: Record<string, Picks>;
  freeWithUploads: Picks;
  anyBudget: Record<string, Picks>;
  comparisons: { id: string; label: string; names: string; ids: string[] }[];
  mapStart: string;
  upgrade: [string, string] | null;
  /** Home's score chart, lowest first. */
  scored: { id: string; name: string; score: number }[];
  /** Sorted by day. The test build adds one far ahead (TEST_PRICE_CHANGE), so one is always still to come. */
  priceSteps: {
    model: string;
    name: string;
    page: string;
    from: string;
    tier: string | null;
    /** The input rate before and after, as a model's page writes it. */
    input: [string, string];
  }[];
  /** What 100K tokens in and 10K out cost today. */
  sampleCost: Record<string, number>;
  retired: string[];
} = JSON.parse(
  process.env.PREBUILT
    ? readFileSync('rules.json', 'utf8')
    : execFileSync('cargo', ['run', '--quiet', '-p', 'rules', '--example', 'for_tests'], {
        encoding: 'utf8',
        maxBuffer: 1 << 26,
      }),
);
