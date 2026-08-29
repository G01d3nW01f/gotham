use super::definition::TargetLanguage;

impl TargetLanguage {
    pub fn as_str(&self) -> &'static str {
        match self {
            TargetLanguage::Curl => "curl",
            TargetLanguage::Python => "python",
            TargetLanguage::Go => "go",
            TargetLanguage::Rust => "rust",
        }
    }
}
