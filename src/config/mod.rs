pub mod settings;
pub mod cli;

pub use settings::Config;
pub use cli::Cli;

#[cfg(test)]
mod tests {
    use super::Config;
    
    #[test]
    fn test_normalize_base_url() {
        // 测试移除末尾斜杠
        assert_eq!(
            Config::normalize_base_url("https://api.openai.com/v1/"),
            "https://api.openai.com/v1"
        );
        
        // 测试移除重复的 chat/completions
        assert_eq!(
            Config::normalize_base_url("https://api.openai.com/v1/chat/completions"),
            "https://api.openai.com/v1"
        );
        
        // 测试正常 URL
        assert_eq!(
            Config::normalize_base_url("https://api.openai.com/v1"),
            "https://api.openai.com/v1"
        );
    }
}
