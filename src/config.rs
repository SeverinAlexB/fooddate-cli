use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub api_key: String,
    pub no_cache: bool,
    pub json_output: bool,
    pub cache_dir: PathBuf,
}

#[derive(Debug, Deserialize, Default)]
struct ConfigFile {
    api_key: Option<String>,
}

impl AppConfig {
    pub fn load(api_key: Option<String>, no_cache: bool, json_output: bool) -> Self {
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from(".cache"))
            .join("fooddata-cli");

        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("fooddata-cli");

        let file_config = load_config_file(&config_dir);

        let api_key = api_key
            .or_else(|| std::env::var("FDC_API_KEY").ok())
            .or(file_config.api_key)
            .unwrap_or_else(|| "DEMO_KEY".to_string());

        if api_key == "DEMO_KEY" {
            tracing::info!(
                "Using DEMO_KEY. Set FDC_API_KEY or add api_key to \
                 ~/.config/fooddata-cli/config.toml for higher rate limits."
            );
        }

        AppConfig {
            api_key,
            no_cache,
            json_output,
            cache_dir,
        }
    }
}

fn load_config_file(config_dir: &Path) -> ConfigFile {
    // Check platform-native dir first, then ~/.config/ as fallback
    let candidates = [
        config_dir.join("config.toml"),
        dirs::home_dir()
            .map(|h| h.join(".config").join("fooddata-cli").join("config.toml"))
            .unwrap_or_default(),
    ];

    for path in &candidates {
        if path.exists()
            && let Ok(content) = std::fs::read_to_string(path)
            && let Ok(cfg) = toml::from_str(&content)
        {
            tracing::debug!("Loaded config from {}", path.display());
            return cfg;
        }
    }

    ConfigFile::default()
}
