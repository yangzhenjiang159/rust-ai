use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "rust-ai")]
#[command(about = "Rust AI 聊天客户端", long_about = None)]
pub struct Cli {
    /// API Key（覆盖环境变量和配置文件）
    #[arg(short = 'k', long = "api-key")]
    pub api_key: Option<String>,
    
    /// API Base URL（覆盖环境变量和配置文件）
    #[arg(short = 'u', long = "base-url")]
    pub base_url: Option<String>,
    
    /// 模型名称（覆盖环境变量和配置文件）
    #[arg(short = 'm', long = "model")]
    pub model: Option<String>,
    
    /// Temperature 参数（0.0-2.0）
    #[arg(short = 't', long = "temperature")]
    pub temperature: Option<f32>,
    
    /// 最大 token 数
    #[arg(long = "max-tokens")]
    pub max_tokens: Option<u32>,
    
    /// 日志级别（trace, debug, info, warn, error）
    #[arg(short = 'l', long = "log-level", default_value = "info")]
    pub log_level: String,
    
    /// 配置文件路径
    #[arg(short = 'c', long = "config")]
    pub config: Option<String>,
    
    /// 启用流式响应
    #[arg(short = 's', long = "stream")]
    pub stream: bool,
    
    /// 列出可用的模型
    #[arg(long = "list-models")]
    pub list_models: bool,
}

