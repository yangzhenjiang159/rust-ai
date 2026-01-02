use std::env;

pub struct Config {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        // 支持多个环境变量名
        let api_key = env::var("OPENAI_API_KEY")
            .or_else(|_| env::var("API_KEY"))
            .map_err(|_| "请设置 OPENAI_API_KEY 或 API_KEY 环境变量")?;
        
        // 获取并规范化 base_url
        let base_url = env::var("API_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());
        
        // 确保 base_url 格式正确（移除末尾的斜杠和可能的重复路径）
        let base_url = Self::normalize_base_url(&base_url);
        
        let config = Self {
            api_key,
            base_url,
            model: env::var("MODEL")
                .unwrap_or_else(|_| "gpt-3.5-turbo".to_string()),
            temperature: env::var("TEMPERATURE")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.7),
            max_tokens: env::var("MAX_TOKENS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1000),
        };
        
        // 打印配置信息（调试用）
        println!("🔧 配置信息:");
        println!("  Base URL: {}", config.base_url);
        println!("  Model: {}", config.model);
        println!("  Temperature: {}", config.temperature);
        println!("  Max Tokens: {}", config.max_tokens);
        println!();
        
        Ok(config)
    }
    
    /// 规范化 base_url，确保格式正确
    fn normalize_base_url(url: &str) -> String {
        let mut url = url.trim().to_string();
        
        // 移除末尾的斜杠
        while url.ends_with('/') {
            url.pop();
        }
        
        // 如果 URL 已经包含了 /chat/completions，移除它（避免路径重复）
        if url.ends_with("/chat/completions") {
            url = url[..url.len() - "/chat/completions".len()].to_string();
        }
        
        // 移除末尾的斜杠（再次，以防万一）
        while url.ends_with('/') {
            url.pop();
        }
        
        url
    }
}

