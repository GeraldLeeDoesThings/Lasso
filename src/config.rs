use std::fs;

use reqwest::Url;
use serde::{Deserialize, Deserializer, de::Visitor};

fn deserialize_url<'de, D>(deserializer: D) -> Result<Url, D::Error>
where
    D: Deserializer<'de>,
{
    struct UrlVisitor;

    impl<'de> Visitor<'de> for UrlVisitor {
        type Value = Url;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string representing a correctly formatted url")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Url::parse(v).map_err(E::custom)
        }
    }
    deserializer.deserialize_str(UrlVisitor {})
}

#[derive(Deserialize, Clone)]
pub struct Config {
    #[serde(deserialize_with = "deserialize_url")]
    pub api_base_url: Url,
    pub api_key: Option<String>,
    #[serde(deserialize_with = "deserialize_url")]
    pub embedding_api_base_url: Url,
    pub embedding_api_key: Option<String>,
    pub default_model: String,
    pub default_system_prompt: String,
}

impl Default for Config {
    fn default() -> Self {
        let config_text = fs::read_to_string("config.toml").expect("Config file missing!");
        toml::from_str(&config_text).expect("Config is malformed!")
    }
}
