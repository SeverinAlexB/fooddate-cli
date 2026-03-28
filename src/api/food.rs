use crate::api::FdcClient;
use crate::error::FdcError;
use crate::model::{FoodDetail, FoodPortion, Nutrient};

impl FdcClient {
    pub async fn get_food(&self, fdc_id: u64) -> Result<FoodDetail, FdcError> {
        let path = format!("/food/{}", fdc_id);
        let params = [("format", "full")];
        let text = self.get(&path, &params).await.map_err(|e| {
            if matches!(e, FdcError::Api(ref msg) if msg.contains("404")) {
                FdcError::NotFound(fdc_id)
            } else {
                e
            }
        })?;

        let raw: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| FdcError::Api(format!("Invalid JSON: {}", e)))?;

        Ok(parse_food_detail(&raw))
    }

    pub async fn get_foods(&self, fdc_ids: &[u64]) -> Result<Vec<FoodDetail>, FdcError> {
        let body = serde_json::json!({
            "fdcIds": fdc_ids,
            "format": "full",
        });

        let text = self.post_json("/foods", &body).await?;
        let raw: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| FdcError::Api(format!("Invalid JSON: {}", e)))?;

        let foods = raw
            .as_array()
            .map(|arr| arr.iter().map(parse_food_detail).collect())
            .unwrap_or_default();

        Ok(foods)
    }
}

fn parse_food_detail(v: &serde_json::Value) -> FoodDetail {
    let nutrients = parse_nutrients(v);
    let portions = parse_portions(v);

    FoodDetail {
        fdc_id: v["fdcId"].as_u64().unwrap_or(0),
        description: v["description"].as_str().unwrap_or("").to_string(),
        data_type: v["dataType"].as_str().unwrap_or("").to_string(),
        brand_owner: v["brandOwner"].as_str().map(String::from),
        brand_name: v["brandName"].as_str().map(String::from),
        gtin_upc: v["gtinUpc"].as_str().map(String::from),
        ingredients: v["ingredients"].as_str().map(String::from),
        food_category: first_str_of(
            v,
            &[
                "foodCategory",
                "wweiaFoodCategory.wweiaFoodCategoryDescription",
            ],
        ),
        published_date: v["publishedDate"].as_str().map(String::from),
        scientific_name: v["scientificName"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from),
        serving_size: v["servingSize"].as_f64(),
        serving_size_unit: v["servingSizeUnit"].as_str().map(String::from),
        household_serving: v["householdServingFullText"].as_str().map(String::from),
        nutrients,
        portions,
    }
}

fn parse_nutrients(v: &serde_json::Value) -> Vec<Nutrient> {
    let arr = match v["foodNutrients"].as_array() {
        Some(a) => a,
        None => return Vec::new(),
    };

    let mut nutrients: Vec<Nutrient> = arr
        .iter()
        .filter_map(|n| {
            // Full detail format: { nutrient: { name, unitName, number }, amount }
            if let Some(inner) = n.get("nutrient") {
                let name = inner["name"].as_str()?;
                let amount = n["amount"].as_f64()?;
                let unit = inner["unitName"].as_str().unwrap_or("").to_string();
                let number = inner["number"]
                    .as_str()
                    .map(String::from)
                    .or_else(|| inner["number"].as_u64().map(|n| n.to_string()));
                return Some(Nutrient {
                    name: name.to_string(),
                    amount,
                    unit,
                    number,
                });
            }

            // Flat format (search-like): { nutrientName, unitName, value, nutrientNumber }
            let name = n["nutrientName"].as_str()?;
            let amount = n["value"].as_f64()?;
            let unit = n["unitName"].as_str().unwrap_or("").to_string();
            let number = n["nutrientNumber"]
                .as_str()
                .map(String::from)
                .or_else(|| n["nutrientNumber"].as_u64().map(|n| n.to_string()));
            Some(Nutrient {
                name: name.to_string(),
                amount,
                unit,
                number,
            })
        })
        .collect();

    // Sort by nutrient number for consistent ordering
    nutrients.sort_by(|a, b| {
        let num_a = a
            .number
            .as_deref()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(9999);
        let num_b = b
            .number
            .as_deref()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(9999);
        num_a.cmp(&num_b)
    });

    nutrients
}

fn parse_portions(v: &serde_json::Value) -> Vec<FoodPortion> {
    let arr = match v["foodPortions"].as_array() {
        Some(a) => a,
        None => return Vec::new(),
    };

    arr.iter()
        .filter_map(|p| {
            let gram_weight = p["gramWeight"].as_f64()?;
            let amount = p["amount"].as_f64().unwrap_or(1.0);
            let modifier = p["modifier"]
                .as_str()
                .or_else(|| p["portionDescription"].as_str())
                .or_else(|| p["measureUnit"].get("name").and_then(|n| n.as_str()))
                .unwrap_or("")
                .to_string();
            Some(FoodPortion {
                amount,
                modifier,
                gram_weight,
            })
        })
        .collect()
}

fn first_str_of(v: &serde_json::Value, paths: &[&str]) -> Option<String> {
    for path in paths {
        let mut current = v;
        for segment in path.split('.') {
            current = &current[segment];
        }
        if let Some(s) = current.as_str()
            && !s.is_empty()
        {
            return Some(s.to_string());
        }
    }
    None
}
