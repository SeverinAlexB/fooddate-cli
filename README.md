# fooddata-cli

A Rust command-line tool for querying [USDA FoodData Central](https://fdc.nal.usda.gov/) nutritional data. Designed for both AI agents and humans — clean commands, Markdown output, works with a free API key.

Uses the [FoodData Central API](https://fdc.nal.usda.gov/api-guide/) directly (no browser needed). Results are cached locally for fast repeat queries.

## Installation

```bash
curl -fsSL https://raw.githubusercontent.com/SeverinAlexB/fooddata-cli/master/install.sh | bash
```

This downloads the latest release binary for your platform and installs it to `/usr/local/bin`. Run the same command again to update.

### Build from source

Requires [Rust](https://www.rust-lang.org/tools/install) (1.85+).

```bash
git clone https://github.com/SeverinAlexB/fooddata-cli.git
cd fooddata-cli
cargo build --release
```

The binary will be at `target/release/fooddata-cli`.

## Usage

```
fooddata-cli <command> [options] [arguments]
```

### Search for foods

```bash
fooddata-cli search "avocado"
fooddata-cli search "chicken breast" --data-type foundation --limit 5
fooddata-cli search "protein bar" --brand "KIND" --nutrients --sort name
fooddata-cli search "yogurt" --data-type branded --limit 20
```

**Options:**

| Flag | Description | Default |
|---|---|---|
| `--limit <n>` | Max results (1-200) | `10` |
| `--sort <method>` | `relevance`, `name`, `id`, `date` | `relevance` |
| `--data-type <type>` | `branded`, `foundation`, `survey`, `sr-legacy` | all types |
| `--brand <name>` | Filter by brand owner | — |
| `--nutrients` | Include key nutrient summary per result | — |

**Example output:**

```markdown
## USDA FoodData Central: "avocado" (2,389 results, showing 3)

### 1. Avocado, raw
- **Type:** Survey (FNDDS)
- **Category:** Other vegetables and combinations
- **Published:** 2024-10-31
- **FDC ID:** [2709223](https://fdc.nal.usda.gov/food-details/2709223/nutrients)

### 2. Oil, avocado
- **Type:** SR Legacy
- **Category:** Fats and Oils
- **Published:** 2019-04-01
- **FDC ID:** [173573](https://fdc.nal.usda.gov/food-details/173573/nutrients)
```

### Get food details

```bash
fooddata-cli food 171705
fooddata-cli food 171705 2187885
fooddata-cli food 171705 --section nutrients
fooddata-cli food 2187885 --section ingredients
```

Accepts one or more numeric FDC IDs.

**Options:**

| Flag | Description |
|---|---|
| `--section <name>` | Show only one section: `overview`, `nutrients`, `ingredients`, `portions` |

**Example output:**

```markdown
# Avocados, raw, all commercial varieties

## Overview
- **FDC ID:** [171705](https://fdc.nal.usda.gov/food-details/171705/nutrients)
- **Type:** SR Legacy
- **Scientific name:** Persea americana

## Nutrients (per 100g)
| Nutrient | Amount |
|----------|--------|
| Protein | 2 g |
| Total lipid (fat) | 14.66 g |
| Carbohydrate, by difference | 8.53 g |
| Energy | 160 kcal |
| ...

## Portions
| Portion | Grams |
|---------|-------|
| cup, pureed | 230 g |
| cup, cubes | 150 g |
```

### Global flags

| Flag | Description | Default |
|---|---|---|
| `--api-key <key>` | FDC API key (higher rate limits) | env `FDC_API_KEY` or `DEMO_KEY` |
| `--no-cache` | Bypass local cache and fetch fresh data | — |
| `--json` | Output raw JSON instead of Markdown | — |

## Configuration

Settings are resolved in order of priority:

1. CLI flags (highest)
2. Environment variable (`FDC_API_KEY`)
3. Config file
4. Defaults (`DEMO_KEY`)

### Config file

Location: `~/.config/fooddata-cli/config.toml`

```toml
api_key = "your-api-key-here"
```

An API key is optional — `DEMO_KEY` works but has lower rate limits. [Get a free key here.](https://fdc.nal.usda.gov/api-key-signup/)

## Data Types

| Type | Description | Best for |
|---|---|---|
| Foundation | Minimally processed reference foods | Detailed nutrient research |
| SR Legacy | USDA Standard Reference historical data | Comprehensive nutrient profiles |
| Branded | Commercial products with UPC/brand info | Finding specific products |
| Survey (FNDDS) | Dietary survey data | Population-level analysis |

## Caching

Results are cached locally to speed up repeated queries:

- **Location:** `~/.cache/fooddata-cli/`
- **Food details TTL:** 30 days
- **Search results TTL:** 1 hour

Every result includes a `Data from:` timestamp so you know how fresh the data is. Use `--no-cache` to bypass the cache and fetch fresh data.

## Claude Code skill

This repo includes a [Claude Code skill](https://code.claude.com/docs/en/skills) that teaches AI agents how to use `fooddata-cli` for nutritional data queries. With the skill installed, Claude can autonomously search for foods, look up nutrients, and answer nutrition questions.

### Install the skill

```bash
/install-plugin fooddata-agent@SeverinAlexB/fooddata-cli
```

### What the agent can do

Once installed, Claude can handle requests like:

- *"What nutrients are in avocado?"*
- *"Find chicken breast nutrition facts"*
- *"How much protein in eggs?"*
- *"What are the ingredients in this product?"*
- *"Compare nutrients in salmon vs chicken"*

The skill guides Claude through multi-step workflows — searching, fetching details, and answering nutrition questions with actual USDA data.

### Requirements

The `fooddata-cli` binary must be available on `PATH`. Build it first:

```bash
cargo build --release
export PATH="$PATH:$(pwd)/target/release"
```
