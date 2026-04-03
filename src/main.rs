use anyhow::{Context, Result};
use clap::Parser;
use std::io::Read;

mod auth;
mod cli;
mod config;
mod email;

use cli::{Cli, Commands};
use config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Send { to, subject, body, file }) => {
            let config = Config::load()?;

            if !config.is_configured() {
                anyhow::bail!("Not configured. Run 'mail-cli login' first.");
            }

            let body_content = match (body, file) {
                (Some(b), _) => b,
                (None, Some(path)) => std::fs::read_to_string(&path)
                    .context(format!("Failed to read file: {}", path))?,
                (None, None) => {
                    let mut buffer = String::new();
                    std::io::stdin().read_to_string(&mut buffer)
                        .context("Failed to read from stdin")?;
                    buffer
                }
            };

            email::send_email(&config, &to, &subject, &body_content).await?;
        }

        Some(Commands::Login) => {
            println!("📧 mail-cli setup wizard");
            println!("=======================");

            let (email, password, smtp_server) = auth::setup_credentials().await?;

            let mut config = Config::new();
            config.email = Some(email);
            config.smtp_server = Some(smtp_server);
            config.smtp_port = Some(587);
            config.access_token = Some(password);

            config.save()?;

            println!("\n✅ Configuration saved!");
            println!("\nRun 'mail-cli test' to verify your setup.");
        }

        Some(Commands::Test) => {
            let config = Config::load()?;

            if !config.is_configured() {
                anyhow::bail!("Not configured. Run 'mail-cli login' first.");
            }

            println!("🧪 Testing email configuration...");

            email::send_test_email(&config).await?;

            println!("\n✅ Test email sent successfully!");
            println!("Check your inbox to confirm delivery.");
        }

        Some(Commands::Config) => {
            let config = Config::load()?;

            println!("📋 Current configuration:");
            println!("========================");
            println!("Email: {}", config.email.as_ref().unwrap_or(&"Not configured".to_string()));
            println!("SMTP Server: {}", config.smtp_server.as_ref().unwrap_or(&"smtp.gmail.com".to_string()));
            println!("SMTP Port: {}", config.smtp_port.unwrap_or(587));
            println!("Configured: {}", if config.is_configured() { "✅ Yes" } else { "❌ No" });
        }

        None => {
            println!("📧 mail-cli - Command line email client");
            println!("\nUsage: mail-cli [COMMAND]");
            println!("\nCommands:");
            println!("  send    Send an email");
            println!("  login   Configure authentication");
            println!("  test    Test configuration");
            println!("  config  Show current configuration");
            println!("\nRun 'mail-cli --help' for more information.");
        }
    }

    Ok(())
}
