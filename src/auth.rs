use anyhow::Result;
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

    println!("\n🌐 SMTP Server:");
    println!("   Common options:");
    println!("   • Gmail: smtp.gmail.com (default)");
    println!("   • Outlook/Hotmail: smtp-mail.outlook.com");
    println!("   • Office365: smtp.office365.com");
    println!("   • Yahoo: smtp.mail.yahoo.com");
    println!("   • iCloud: smtp.mail.me.com");
    println!("   • ProtonMail: smtp.protonmail.ch");
    print!("\n> Press Enter for default (smtp.gmail.com): ");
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
