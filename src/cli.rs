use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "fooddata-cli",
    version,
    about = "Search USDA FoodData Central for nutritional data from the command line"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// FDC API key (or set FDC_API_KEY env var; DEMO_KEY used as fallback)
    #[arg(long, global = true)]
    pub api_key: Option<String>,

    /// Bypass local cache
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// Output raw JSON instead of Markdown
    #[arg(long, global = true)]
    pub json: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Search foods by keyword
    Search {
        /// Search query (e.g., "chicken breast", "vitamin c orange")
        query: String,

        /// Max results (1-200)
        #[arg(long, default_value = "10")]
        limit: u32,

        /// Sort order
        #[arg(long, value_enum, default_value_t = SortOrder::Relevance)]
        sort: SortOrder,

        /// Filter by data type
        #[arg(long, value_enum)]
        data_type: Option<DataType>,

        /// Filter by brand owner
        #[arg(long)]
        brand: Option<String>,

        /// Include nutrient summary in results
        #[arg(long)]
        nutrients: bool,
    },

    /// Get detailed nutritional info for one or more foods
    Food {
        /// One or more FDC IDs (numeric)
        #[arg(required = true)]
        fdc_id: Vec<u64>,

        /// Show only a specific section
        #[arg(long, value_enum)]
        section: Option<FoodSection>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortOrder {
    Relevance,
    Name,
    Id,
    Date,
}

impl SortOrder {
    pub fn as_api_params(self) -> Option<(&'static str, &'static str)> {
        match self {
            SortOrder::Relevance => None,
            SortOrder::Name => Some(("lowercaseDescription.keyword", "asc")),
            SortOrder::Id => Some(("fdcId", "asc")),
            SortOrder::Date => Some(("publishedDate", "desc")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DataType {
    Branded,
    Foundation,
    Survey,
    SrLegacy,
}

impl DataType {
    pub fn as_api_param(self) -> &'static str {
        match self {
            DataType::Branded => "Branded",
            DataType::Foundation => "Foundation",
            DataType::Survey => "Survey (FNDDS)",
            DataType::SrLegacy => "SR Legacy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FoodSection {
    Overview,
    Nutrients,
    Ingredients,
    Portions,
}
