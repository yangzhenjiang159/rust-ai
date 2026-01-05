#[cfg(test)]
mod tests {
    use rust_ai::config::Config;
    
    #[test]
    fn test_config_normalize_url() {
        // 测试 URL 规范化
        let url1 = "https://api.openai.com/v1/";
        let normalized = Config::normalize_base_url(url1);
        assert_eq!(normalized, "https://api.openai.com/v1");
        
        let url2 = "https://api.openai.com/v1/chat/completions";
        let normalized2 = Config::normalize_base_url(url2);
        assert_eq!(normalized2, "https://api.openai.com/v1");
    }
}

