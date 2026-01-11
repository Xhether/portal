use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub server: ServerSettings,
    pub mongodb: MongoDbSettings,
    pub cdp: CdpSettings,
    pub budget: BudgetSettings,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct MongoDbSettings {
    pub uri: String,
    pub database: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CdpSettings {
    pub api_key_name: String,
    pub api_key_private_key: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct BudgetSettings {
    pub warning_threshold: f64,
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let config = Config::builder()
            // Start with default config file
            .add_source(File::with_name("config/default").required(false))
            // Add environment-specific config
            .add_source(
                File::with_name(&format!(
                    "config/{}",
                    std::env::var("RUN_ENV").unwrap_or_else(|_| "development".into())
                ))
                .required(false),
            )
            // Override with environment variables
            // E.g., SERVER_PORT=3000 maps to server.port
            .add_source(
                Environment::default()
                    .separator("_")
                    .try_parsing(true),
            )
            .build()?;

        config.try_deserialize()
    }

    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            server: ServerSettings {
                host: "0.0.0.0".to_string(),
                port: 8080,
            },
            mongodb: MongoDbSettings {
                uri: "mongodb://localhost:27017".to_string(),
                database: "x402_gateway".to_string(),
            },
            cdp: CdpSettings {
                api_key_name: String::new(),
                api_key_private_key: String::new(),
            },
            budget: BudgetSettings {
                warning_threshold: 0.8,
            },
        }
    }
}
