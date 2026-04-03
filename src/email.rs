use anyhow::{Context, Result};
use lettre::message::{header, Mailbox, Message, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{SmtpTransport, Transport};

use crate::config::Config;

pub async fn send_email(
    config: &Config,
    to: &str,
    subject: &str,
    body: &str,
) -> Result<()> {
    let from_email = config.email.as_ref()
        .context("Email not configured")?;

    let from: Mailbox = from_email.parse()
        .context("Invalid sender email")?;
    let to_mailbox: Mailbox = to.parse()
        .context("Invalid recipient email")?;

    let email = Message::builder()
        .from(from)
        .to(to_mailbox)
        .subject(subject)
        .header(header::ContentType::TEXT_PLAIN)
        .singlepart(SinglePart::plain(body.to_string()))
        .context("Failed to build email")?;

    let smtp_server = config.smtp_server.as_deref().unwrap_or("smtp.gmail.com");
    let smtp_port = config.smtp_port.unwrap_or(587);

    let credentials = if let Some(password) = &config.access_token {
        Credentials::new(from_email.clone(), password.clone())
    } else {
        anyhow::bail!("No credentials available");
    };

    println!("📤 Sending email to: {}", to);

    let mailer = SmtpTransport::starttls_relay(smtp_server)
        .context("Failed to create SMTP transport")?
        .port(smtp_port)
        .credentials(credentials)
        .build();

    mailer.send(&email)
        .context("Failed to send email")?;

    println!("✅ Email sent successfully!");

    Ok(())
}

pub async fn send_test_email(config: &Config) -> Result<()> {
    let email = config.email.as_ref()
        .context("Email not configured")?;

    send_email(
        config,
        email,
        "Test email from mail-cli",
        "This is a test email sent from your mail-cli installation. If you received this, everything is working correctly!",
    ).await
}
