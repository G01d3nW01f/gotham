use clap::{Parser, ValueEnum};

#[derive(ValueEnum, Clone, Debug, PartialEq)]
pub enum TargetLanguage {
    Curl,
    Python,
    Go,
    Rust,
}

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Intercept HTTP traffic and convert to code snippets"
)]
pub struct Cli {
    /// Port for the local proxy server
    #[arg(short = 'p', long, default_value = "8080")]
    pub port: u16,

    /// Target programming language
    #[arg(short = 't', long, value_enum, default_value_t = TargetLanguage::Curl)]
    pub target: TargetLanguage,

    /// Output file path
    #[arg(short = 'o', long, default_value = "request.txt")]
    pub output: String,
}

pub struct CapturedRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
