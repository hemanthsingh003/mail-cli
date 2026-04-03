use anyhow::{Context, Result};
use dirs::config_dir;
use keyring::Entry;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

const SERVICE_NAME: &str = "mail-cli";
const KEYRING_USER: &str = "default";

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    pub email: Option<String>,
    pub smtp_server: Option<String>,
    pub smtp_port: Option<u16>,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if config_path.exists() {
            let content = fs::read_to_string(&config_path).context("Failed to read config file")?;
            let mut config: Config =
                toml::from_str(&content).context("Failed to parse config file")?;

            // Try to load secrets from keyring
            if let Ok(entry) = Entry::new(SERVICE_NAME, KEYRING_USER) {
                if let Ok(secrets_json) = entry.get_password() {
                    if let Ok(secrets) = serde_json::from_str::<ConfigSecrets>(&secrets_json) {
                        config.access_token = secrets.access_token;
                        config.refresh_token = secrets.refresh_token;
                    }
                }
            }

            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;
        let config_dir = config_path.parent().unwrap();

        fs::create_dir_all(config_dir).context("Failed to create config directory")?;

        // Save non-sensitive config
        let public_config = PublicConfig {
            email: self.email.clone(),
            smtp_server: self.smtp_server.clone(),
            smtp_port: self.smtp_port,
        };

        let content =
            toml::to_string_pretty(&public_config).context("Failed to serialize config")?;

        let mut file = File::create(&config_path).context("Failed to create config file")?;
        file.write_all(content.as_bytes())
            .context("Failed to write config file")?;

        // Save secrets to keyring
        if let Ok(entry) = Entry::new(SERVICE_NAME, KEYRING_USER) {
            let secrets = ConfigSecrets {
                access_token: self.access_token.clone(),
                refresh_token: self.refresh_token.clone(),
            };

            if let Ok(secrets_json) = serde_json::to_string(&secrets) {
                let _ = entry.set_password(&secrets_json);
            }
        }

        // Set secure permissions on Unix
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&config_path, fs::Permissions::from_mode(0o600));
        }

        Ok(())
    }

    pub fn is_configured(&self) -> bool {
        self.email.is_some() && self.access_token.is_some()
    }

    fn config_path() -> Result<PathBuf> {
        Ok(config_dir()
            .context("Could not find config directory")?
            .join("mail-cli")
            .join("config.toml"))
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct PublicConfig {
    pub email: Option<String>,
    pub smtp_server: Option<String>,
    pub smtp_port: Option<u16>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ConfigSecrets {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
}
