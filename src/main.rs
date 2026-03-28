mod api;
mod cache;
mod cli;
mod config;
mod error;
mod model;
mod output;

use anyhow::Result;
use clap::Parser;

use crate::api::FdcClient;
use crate::cache::Cache;
use crate::cli::{Cli, Commands, FoodSection};
use crate::config::AppConfig;
use crate::model::{FoodDetail, SearchResult};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "fooddata_cli=warn".into()),
        )
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();

    let config = AppConfig::load(cli.api_key, cli.no_cache, cli.json);

    ctrlc::set_handler(|| std::process::exit(130))?;

    let client = FdcClient::new(config.api_key.clone());
    let cache = Cache::new(config.cache_dir.clone(), config.no_cache);

    match cli.command {
        Commands::Search {
            query,
            limit,
            sort,
            data_type,
            brand,
            nutrients,
        } => {
            let params = SearchParams {
                query,
                limit,
                sort,
                data_type,
                brand,
                show_nutrients: nutrients,
            };
            cmd_search(&client, &cache, &config, params).await?;
        }
        Commands::Food { fdc_id, section } => {
            cmd_food(&client, &cache, &config, fdc_id, section).await?;
        }
    }

    Ok(())
}

struct SearchParams {
    query: String,
    limit: u32,
    sort: cli::SortOrder,
    data_type: Option<cli::DataType>,
    brand: Option<String>,
    show_nutrients: bool,
}

async fn cmd_search(
    client: &FdcClient,
    cache: &Cache,
    config: &AppConfig,
    params: SearchParams,
) -> Result<()> {
    let limit = params.limit.clamp(1, 200);

    anyhow::ensure!(!params.query.is_empty(), "Search query cannot be empty");

    let cache_key = format!(
        "{}:{}:{}:{:?}:{}",
        params.query,
        limit,
        params
            .sort
            .as_api_params()
            .map(|(s, _)| s)
            .unwrap_or("relevance"),
        params.data_type.map(|dt| dt.as_api_param()),
        params.brand.as_deref().unwrap_or(""),
    );

    if let Some((result, cached_at)) = cache.get_search::<SearchResult>(&cache_key) {
        if config.json_output {
            println!("{}", serde_json::to_string_pretty(&result)?);
        } else {
            print!(
                "{}",
                output::format_search_results(&result, params.show_nutrients, Some(cached_at))
            );
        }
        return Ok(());
    }

    let result = client
        .search(
            &params.query,
            limit,
            params.sort,
            params.data_type,
            params.brand.as_deref(),
        )
        .await?;

    if let Err(e) = cache.set_search(&cache_key, &result) {
        tracing::warn!("Failed to cache search result: {}", e);
    }

    if config.json_output {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else {
        print!(
            "{}",
            output::format_search_results(&result, params.show_nutrients, None)
        );
    }

    Ok(())
}

async fn cmd_food(
    client: &FdcClient,
    cache: &Cache,
    config: &AppConfig,
    fdc_ids: Vec<u64>,
    section: Option<FoodSection>,
) -> Result<()> {
    let mut foods: Vec<(FoodDetail, Option<u64>)> = Vec::with_capacity(fdc_ids.len());
    let mut missing_ids: Vec<u64> = Vec::new();
    let mut missing_indices: Vec<usize> = Vec::new();

    for (i, &fdc_id) in fdc_ids.iter().enumerate() {
        if let Some((detail, cached_at)) = cache.get_food::<FoodDetail>(fdc_id) {
            foods.push((detail, Some(cached_at)));
        } else {
            foods.push((
                FoodDetail {
                    fdc_id,
                    description: String::new(),
                    data_type: String::new(),
                    brand_owner: None,
                    brand_name: None,
                    gtin_upc: None,
                    ingredients: None,
                    food_category: None,
                    published_date: None,
                    scientific_name: None,
                    serving_size: None,
                    serving_size_unit: None,
                    household_serving: None,
                    nutrients: Vec::new(),
                    portions: Vec::new(),
                },
                None,
            ));
            missing_ids.push(fdc_id);
            missing_indices.push(i);
        }
    }

    if !missing_ids.is_empty() {
        let fetched = if missing_ids.len() == 1 {
            vec![client.get_food(missing_ids[0]).await?]
        } else {
            client.get_foods(&missing_ids).await?
        };

        for detail in fetched {
            if let Err(e) = cache.set_food(detail.fdc_id, &detail) {
                tracing::warn!("Failed to cache food {}: {}", detail.fdc_id, e);
            }
            if let Some(idx_pos) = missing_ids.iter().position(|&id| id == detail.fdc_id) {
                let original_idx = missing_indices[idx_pos];
                foods[original_idx] = (detail, None);
            }
        }
    }

    if config.json_output {
        if foods.len() == 1 {
            println!("{}", serde_json::to_string_pretty(&foods[0].0)?);
        } else {
            let details: Vec<&FoodDetail> = foods.iter().map(|(d, _)| d).collect();
            println!("{}", serde_json::to_string_pretty(&details)?);
        }
    } else {
        let mut parts: Vec<String> = Vec::new();
        for (detail, cached_at) in &foods {
            parts.push(output::format_food_detail(detail, section, *cached_at));
        }
        print!("{}", parts.join("\n---\n\n"));
    }

    Ok(())
}
