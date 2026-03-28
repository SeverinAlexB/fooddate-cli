use crate::api::FdcClient;
use crate::cli::{DataType, SortOrder};
use crate::error::FdcError;
use crate::model::{FoodSummary, Nutrient, SearchResult};

impl FdcClient {
    pub async fn search(
        &self,
        query: &str,
        page_size: u32,
        sort: SortOrder,
        data_type: Option<DataType>,
        brand_owner: Option<&str>,
    ) -> Result<SearchResult, FdcError> {
        let mut body = serde_json::json!({
            "query": query,
            "pageSize": page_size,
        });

        if let Some((sort_by, sort_order)) = sort.as_api_params() {
            body["sortBy"] = serde_json::json!(sort_by);
            body["sortOrder"] = serde_json::json!(sort_order);
        }

        if let Some(dt) = data_type {
            body["dataType"] = serde_json::json!([dt.as_api_param()]);
        }

        if let Some(brand) = brand_owner {
            body["brandOwner"] = serde_json::json!(brand);
        }

        let text = self.post_json("/foods/search", &body).await?;
        let raw: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| FdcError::Api(format!("Invalid JSON: {}", e)))?;

        let total_hits = raw["totalHits"].as_u64().unwrap_or(0);

        let foods = raw["foods"]
            .as_array()
            .map(|arr| arr.iter().map(parse_search_food).collect())
            .unwrap_or_default();

        Ok(SearchResult {
            query: query.to_string(),
            total_hits,
            foods,
        })
    }
}

fn parse_search_food(v: &serde_json::Value) -> FoodSummary {
    let nutrients = v["foodNutrients"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|n| {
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
                .collect()
        })
        .unwrap_or_default();

    FoodSummary {
        fdc_id: v["fdcId"].as_u64().unwrap_or(0),
        description: v["description"].as_str().unwrap_or("").to_string(),
        data_type: v["dataType"].as_str().unwrap_or("").to_string(),
        brand_owner: v["brandOwner"].as_str().map(String::from),
        brand_name: v["brandName"].as_str().map(String::from),
        gtin_upc: v["gtinUpc"].as_str().map(String::from),
        ingredients: v["ingredients"].as_str().map(String::from),
        food_category: v["foodCategory"].as_str().map(String::from),
        published_date: v["publishedDate"].as_str().map(String::from),
        serving_size: v["servingSize"].as_f64(),
        serving_size_unit: v["servingSizeUnit"].as_str().map(String::from),
        nutrients,
    }
}
