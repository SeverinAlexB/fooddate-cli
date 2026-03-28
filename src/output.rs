use crate::cli::FoodSection;
use crate::model::{FoodDetail, FoodSummary, Nutrient, SearchResult};
use std::fmt::Write;

// Key nutrients to show in search summaries (by nutrient number)
const KEY_NUTRIENT_NUMBERS: &[&str] = &[
    "208", // Energy (kcal)
    "203", // Protein
    "204", // Total fat
    "205", // Carbohydrates
    "291", // Fiber
    "269", // Total sugars
    "307", // Sodium
];

pub fn format_search_results(
    result: &SearchResult,
    show_nutrients: bool,
    cached_at: Option<u64>,
) -> String {
    let mut out = String::new();

    writeln!(
        out,
        "## USDA FoodData Central: \"{}\" ({} results, showing {})\n",
        result.query,
        format_number(result.total_hits),
        result.foods.len(),
    )
    .unwrap();

    if result.foods.is_empty() {
        writeln!(out, "No results found.\n").unwrap();
        if let Some(ts) = cached_at {
            write!(out, "{}", format_cached_at(ts)).unwrap();
        }
        return out;
    }

    for (i, food) in result.foods.iter().enumerate() {
        write_search_item(&mut out, i + 1, food, show_nutrients);
    }

    if let Some(ts) = cached_at {
        write!(out, "{}", format_cached_at(ts)).unwrap();
    }

    out
}

fn write_search_item(out: &mut String, index: usize, food: &FoodSummary, show_nutrients: bool) {
    writeln!(out, "### {}. {}", index, food.description).unwrap();

    writeln!(out, "- **Type:** {}", food.data_type).unwrap();

    if let Some(ref brand) = food.brand_owner {
        writeln!(out, "- **Brand:** {}", brand).unwrap();
    }
    if let Some(ref category) = food.food_category {
        writeln!(out, "- **Category:** {}", category).unwrap();
    }
    if let Some(ref upc) = food.gtin_upc {
        writeln!(out, "- **UPC:** {}", upc).unwrap();
    }
    if let Some(ref date) = food.published_date {
        writeln!(out, "- **Published:** {}", date).unwrap();
    }

    writeln!(out, "- **FDC ID:** {}", format_fdc_link(food.fdc_id),).unwrap();

    if show_nutrients && !food.nutrients.is_empty() {
        writeln!(out).unwrap();
        write_nutrient_summary(out, &food.nutrients);
    }

    writeln!(out).unwrap();
}

fn write_nutrient_summary(out: &mut String, nutrients: &[Nutrient]) {
    let key: Vec<&Nutrient> = KEY_NUTRIENT_NUMBERS
        .iter()
        .filter_map(|&num| nutrients.iter().find(|n| n.number.as_deref() == Some(num)))
        .collect();

    if key.is_empty() {
        return;
    }

    writeln!(out, "  | Nutrient | Per 100g |").unwrap();
    writeln!(out, "  |----------|----------|").unwrap();
    for n in key {
        writeln!(
            out,
            "  | {} | {} |",
            n.name,
            format_nutrient_value(n.amount, &n.unit),
        )
        .unwrap();
    }
}

pub fn format_food_detail(
    food: &FoodDetail,
    section: Option<FoodSection>,
    cached_at: Option<u64>,
) -> String {
    let mut out = String::new();

    let sections = match section {
        Some(s) => vec![s],
        None => vec![
            FoodSection::Overview,
            FoodSection::Nutrients,
            FoodSection::Ingredients,
            FoodSection::Portions,
        ],
    };

    writeln!(out, "# {}\n", food.description).unwrap();

    for s in &sections {
        match s {
            FoodSection::Overview => write_overview(&mut out, food),
            FoodSection::Nutrients => write_nutrients(&mut out, food),
            FoodSection::Ingredients => write_ingredients(&mut out, food),
            FoodSection::Portions => write_portions(&mut out, food),
        }
    }

    if let Some(ts) = cached_at {
        write!(out, "{}", format_cached_at(ts)).unwrap();
    }

    out
}

fn write_overview(out: &mut String, food: &FoodDetail) {
    writeln!(out, "## Overview\n").unwrap();

    writeln!(out, "- **FDC ID:** {}", format_fdc_link(food.fdc_id)).unwrap();
    writeln!(out, "- **Type:** {}", food.data_type).unwrap();

    if let Some(ref cat) = food.food_category {
        writeln!(out, "- **Category:** {}", cat).unwrap();
    }
    if let Some(ref brand) = food.brand_owner {
        writeln!(out, "- **Brand:** {}", brand).unwrap();
    }
    if let Some(ref brand_name) = food.brand_name
        && food.brand_owner.as_deref() != Some(brand_name)
    {
        writeln!(out, "- **Brand name:** {}", brand_name).unwrap();
    }
    if let Some(ref upc) = food.gtin_upc {
        writeln!(out, "- **UPC:** {}", upc).unwrap();
    }
    if let Some(ref date) = food.published_date {
        writeln!(out, "- **Published:** {}", date).unwrap();
    }
    if let Some(ref sci) = food.scientific_name {
        writeln!(out, "- **Scientific name:** {}", sci).unwrap();
    }
    if let Some(size) = food.serving_size {
        let unit = food.serving_size_unit.as_deref().unwrap_or("g");
        writeln!(
            out,
            "- **Serving size:** {} {}",
            format_amount(size),
            unit.to_lowercase()
        )
        .unwrap();
    }
    if let Some(ref hs) = food.household_serving {
        writeln!(out, "- **Household serving:** {}", hs).unwrap();
    }

    writeln!(out).unwrap();
}

fn write_nutrients(out: &mut String, food: &FoodDetail) {
    if food.nutrients.is_empty() {
        return;
    }

    writeln!(out, "## Nutrients (per 100g)\n").unwrap();
    writeln!(out, "| Nutrient | Amount |").unwrap();
    writeln!(out, "|----------|--------|").unwrap();

    for n in &food.nutrients {
        writeln!(
            out,
            "| {} | {} |",
            n.name,
            format_nutrient_value(n.amount, &n.unit),
        )
        .unwrap();
    }

    writeln!(out).unwrap();
}

fn write_ingredients(out: &mut String, food: &FoodDetail) {
    let ingredients = match food.ingredients.as_deref() {
        Some(s) if !s.is_empty() => s,
        _ => return,
    };

    writeln!(out, "## Ingredients\n").unwrap();
    writeln!(out, "{}\n", ingredients).unwrap();
}

fn write_portions(out: &mut String, food: &FoodDetail) {
    if food.portions.is_empty() {
        return;
    }

    writeln!(out, "## Portions\n").unwrap();
    writeln!(out, "| Portion | Grams |").unwrap();
    writeln!(out, "|---------|-------|").unwrap();

    for p in &food.portions {
        let label = if p.amount == 1.0 {
            p.modifier.clone()
        } else {
            format!("{} {}", format_amount(p.amount), p.modifier)
        };
        writeln!(out, "| {} | {} g |", label, format_amount(p.gram_weight)).unwrap();
    }

    writeln!(out).unwrap();
}

fn format_fdc_link(fdc_id: u64) -> String {
    format!(
        "[{}](https://fdc.nal.usda.gov/food-details/{}/nutrients)",
        fdc_id, fdc_id
    )
}

fn format_nutrient_value(amount: f64, unit: &str) -> String {
    let unit_lower = normalize_unit(unit);
    format!("{} {}", format_amount(amount), unit_lower)
}

fn normalize_unit(unit: &str) -> String {
    match unit.to_uppercase().as_str() {
        "G" => "g".to_string(),
        "MG" => "mg".to_string(),
        "UG" | "µG" => "mcg".to_string(),
        "KCAL" => "kcal".to_string(),
        "KJ" => "kJ".to_string(),
        "IU" => "IU".to_string(),
        other => other.to_lowercase(),
    }
}

fn format_amount(val: f64) -> String {
    if val == val.floor() && val.abs() < 1_000_000.0 {
        format!("{}", val as i64)
    } else {
        let s = format!("{:.2}", val);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn format_number(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut result = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            result.push(',');
        }
        result.push(b as char);
    }
    result
}

fn format_cached_at(cached_at: u64) -> String {
    let secs = cached_at;
    let mins = secs / 60;
    let hours = mins / 60;
    let days = hours / 24;

    // Simple date calculation from unix timestamp
    let mut y = 1970i64;
    let mut remaining_days = days as i64;

    loop {
        let days_in_year = if is_leap_year(y) { 366 } else { 365 };
        if remaining_days < days_in_year {
            break;
        }
        remaining_days -= days_in_year;
        y += 1;
    }

    let month_days = if is_leap_year(y) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    let mut m = 0usize;
    for (i, &md) in month_days.iter().enumerate() {
        if remaining_days < md {
            m = i;
            break;
        }
        remaining_days -= md;
    }

    let d = remaining_days + 1;
    let h = hours % 24;
    let mi = mins % 60;

    format!(
        "\n*Data from: {}-{:02}-{:02} {:02}:{:02} UTC*\n",
        y,
        m + 1,
        d,
        h,
        mi
    )
}

fn is_leap_year(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
