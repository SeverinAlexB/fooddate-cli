---
name: fooddata-agent
description: Query USDA FoodData Central nutritional data using the fooddata-cli command-line tool. Use when the user needs to find foods, look up nutrition facts, compare nutrients, or get ingredient information. Triggers include questions like "What nutrients are in avocado?", "Find chicken breast nutrition", "How much protein in eggs?", "Search for low sodium foods", "What are the ingredients in this product?", or "Compare nutritional values of different foods".
---

# fooddata-agent

Use the `fooddata-cli` binary to query USDA FoodData Central for nutritional data. It uses the free FDC API (no browser needed). Results are cached locally. Every result includes a `Data from:` timestamp — use `--no-cache` if the data is stale.

## Commands

### Search

```bash
fooddata-cli search "<query>" [--limit <n>] [--sort <method>] [--data-type <type>] [--brand <name>] [--nutrients]
```

- `--limit`: max results, 1-200 (default 10)
- `--sort`: `relevance` (default), `name`, `id`, `date`
- `--data-type`: `branded`, `foundation`, `survey`, `sr-legacy`
- `--brand`: filter by brand owner (Branded foods only)
- `--nutrients`: include key nutrient summary per result

Output: Markdown list with food name, type, brand, category, FDC ID link.

### Food details

```bash
fooddata-cli food <fdc-id> [fdc-id...] [--section <name>]
```

Accepts one or more numeric FDC IDs.

`--section` options: `overview`, `nutrients`, `ingredients`, `portions`

Output: Full Markdown with overview, nutrient table, ingredients, portion sizes.

### Global flags

- `--api-key <key>`: FDC API key (or set `FDC_API_KEY` env var; `DEMO_KEY` used as fallback)
- `--no-cache`: bypass local cache
- `--json`: output raw JSON instead of Markdown

## Data Types

- **Foundation** — Minimally processed reference foods with detailed nutrients (best for research)
- **SR Legacy** — USDA Standard Reference historical data (comprehensive nutrient profiles)
- **Branded** — Commercial products with UPC codes, brand info, and ingredients
- **Survey (FNDDS)** — Foods from dietary survey data

## Workflows

### 1. Look up nutritional facts for a food

```bash
fooddata-cli search "avocado" --data-type sr-legacy --limit 3
fooddata-cli food 171705 --section nutrients
```

### 2. Find branded products by brand

```bash
fooddata-cli search "protein bar" --brand "KIND" --nutrients --limit 5
```

### 3. Get ingredients for a packaged food

```bash
fooddata-cli search "greek yogurt" --data-type branded --limit 5
fooddata-cli food 2187885 --section ingredients
```

### 4. Compare nutrients across foods

```bash
fooddata-cli food 171705 173944 171688
```

Fetch multiple foods at once and compare their nutrient tables side by side.

### 5. Find foundation foods for research

```bash
fooddata-cli search "salmon" --data-type foundation --nutrients --limit 5
```

Foundation foods have the most detailed and analytically-derived nutrient data.

### 6. Check portion sizes

```bash
fooddata-cli food 171705 --section portions
```

### 7. Get raw JSON for programmatic processing

```bash
fooddata-cli search "milk" --json --limit 5
fooddata-cli food 171705 --json
```

## Tips

- Use `--data-type foundation` or `--data-type sr-legacy` for the most complete nutrient profiles
- Use `--data-type branded` when looking for specific commercial products
- Use `--nutrients` on search to quickly scan key macros without fetching full details
- Use `--brand` to narrow branded food searches to a specific manufacturer
- Use `--json` for programmatic processing or piping to other tools
- Set `FDC_API_KEY` in your shell profile for higher rate limits (get a free key at https://fdc.nal.usda.gov/api-key-signup/)
- FDC IDs are visible in search results and can be used directly with the `food` command
