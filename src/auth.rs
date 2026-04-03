use anyhow::{Context, Result};
use std::io::Write;

pub async fn setup_credentials() -> Result<(String, String, String)> {
    println!("\n📧 Email configuration");
    println!("=======================");

    println!("\n📝 Please enter your email address:");
    print!("> ");
    std::io::stdout().flush()?;
    let mut email = String::new();
    std::io::stdin().read_line(&mut email)?;
    let email = email.trim().to_string();

    println!("\n🔑 Please enter your app password:");
    println!("   (For Gmail: Enable 2FA then create app password at https://myaccount.google.com/apppasswords)");
    print!("> ");
    std::io::stdout().flush()?;
    let mut password = String::new();
    std::io::stdin().read_line(&mut password)?;
    let password = password.trim().to_string();

    println!("\n🌐 SMTP Server (default: smtp.gmail.com):");
    print!("> ");
    std::io::stdout().flush()?;
    let mut smtp_server = String::new();
    std::io::stdin().read_line(&mut smtp_server)?;
    let smtp_server = smtp_server.trim().to_string();
    let smtp_server = if smtp_server.is_empty() {
        "smtp.gmail.com".to_string()
    } else {
        smtp_server
    };

    Ok((email, password, smtp_server))
}
