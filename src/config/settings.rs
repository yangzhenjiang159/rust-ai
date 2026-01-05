use std::env;
use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub max_history: Option<usize>,
    pub log_level: Option<String>,
}

impl Config {
    /// 从环境变量和配置文件加载配置
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        // 首先尝试从配置文件加载
        let mut config = Self::load_from_file().unwrap_or_else(|_| {
            log::debug!("未找到配置文件，使用默认配置");
            Self::default()
        });
        
        // 环境变量优先级更高，会覆盖配置文件的值
        if let Ok(api_key) = env::var("OPENAI_API_KEY").or_else(|_| env::var("API_KEY")) {
            config.api_key = api_key;
        }
        
        if let Ok(base_url) = env::var("API_BASE_URL") {
            config.base_url = Self::normalize_base_url(&base_url);
        }
        
        if let Ok(model) = env::var("MODEL") {
            config.model = model;
        }
        
        if let Ok(temp) = env::var("TEMPERATURE") {
            if let Ok(t) = temp.parse::<f32>() {
                config.temperature = t;
            }
        }
        
        if let Ok(max_tokens) = env::var("MAX_TOKENS") {
            if let Ok(m) = max_tokens.parse::<u32>() {
                config.max_tokens = m;
            }
        }
        
        if let Ok(log_level) = env::var("LOG_LEVEL") {
            config.log_level = Some(log_level);
        }
        
        // 验证配置
        if config.api_key.is_empty() {
            return Err("请设置 OPENAI_API_KEY 或 API_KEY 环境变量，或在配置文件中设置 api_key".into());
        }
        
        Ok(config)
    }
    
    /// 从 CLI 参数更新配置
    pub fn update_from_cli(&mut self, api_key: Option<String>, base_url: Option<String>, 
                          model: Option<String>, temperature: Option<f32>, 
                          max_tokens: Option<u32>, log_level: Option<String>) {
        if let Some(key) = api_key {
            self.api_key = key;
        }
        if let Some(url) = base_url {
            self.base_url = Self::normalize_base_url(&url);
        }
        if let Some(m) = model {
            self.model = m;
        }
        if let Some(temp) = temperature {
            self.temperature = temp;
        }
        if let Some(max) = max_tokens {
            self.max_tokens = max;
        }
        if let Some(level) = log_level {
            self.log_level = Some(level);
        }
    }
    
    /// 从配置文件加载
    fn load_from_file() -> Result<Self, Box<dyn std::error::Error>> {
        // 查找配置文件，按优先级：当前目录 -> 用户配置目录 -> 项目目录
        let config_paths = vec![
            PathBuf::from("config.toml"),
            PathBuf::from(".rust-ai.toml"),
        ];
        
        // 如果 dirs crate 可用，添加用户配置目录
        #[cfg(feature = "dirs")]
        let mut config_paths = config_paths;
        #[cfg(feature = "dirs")]
        {
            if let Some(mut config_dir) = dirs::config_dir() {
                config_dir.push("rust-ai");
                config_dir.push("config.toml");
                config_paths.push(config_dir);
            }
        }
        
        for path in config_paths {
            if path.exists() {
                log::info!("从文件加载配置: {}", path.display());
                let content = fs::read_to_string(&path)?;
                let config: ConfigFile = toml::from_str(&content)?;
                return Ok(config.into());
            }
        }
        
        Err("未找到配置文件".into())
    }
    
    /// 规范化 base_url，确保格式正确
    pub fn normalize_base_url(url: &str) -> String {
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
    
    /// 打印配置信息
    pub fn print(&self) {
        log::info!("🔧 配置信息:");
        log::info!("  Base URL: {}", self.base_url);
        log::info!("  Model: {}", self.model);
        log::info!("  Temperature: {}", self.temperature);
        log::info!("  Max Tokens: {}", self.max_tokens);
        if let Some(max_h) = self.max_history {
            log::info!("  Max History: {}", max_h);
        }
    }
    
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: "https://api.openai.com/v1".to_string(),
            model: "gpt-3.5-turbo".to_string(),
            temperature: 0.7,
            max_tokens: 1000,
            max_history: Some(20),
            log_level: Some("info".to_string()),
        }
    }
}

#[derive(Debug, Deserialize)]
struct ConfigFile {
    api_key: Option<String>,
    base_url: Option<String>,
    model: Option<String>,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
    max_history: Option<usize>,
    log_level: Option<String>,
}

impl From<ConfigFile> for Config {
    fn from(file: ConfigFile) -> Self {
        Self {
            api_key: file.api_key.unwrap_or_default(),
            base_url: file.base_url
                .map(|u| Config::normalize_base_url(&u))
                .unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
            model: file.model.unwrap_or_else(|| "gpt-3.5-turbo".to_string()),
            temperature: file.temperature.unwrap_or(0.7),
            max_tokens: file.max_tokens.unwrap_or(1000),
            max_history: file.max_history,
            log_level: file.log_level,
        }
    }
}
