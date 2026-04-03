use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub enum Commands {
    /// Send an email
    Send {
        /// Recipient email address
        #[arg(short, long)]
        to: String,

        /// Email subject
        #[arg(short, long)]
        subject: String,

        /// Email body (optional, reads from stdin if not provided)
        #[arg(short, long)]
        body: Option<String>,

        /// Path to file containing email body
        #[arg(short = 'f', long)]
        file: Option<String>,
    },

    /// Login and configure credentials
    Login,

    /// Test configuration and send test email
    Test,

    /// Show current configuration
    Config,
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}
