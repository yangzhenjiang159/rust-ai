mod config;
mod http;
mod api;
mod models;
mod chat;
mod ui;

use config::{Config, Cli};
use ui::run_interactive_chat;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 解析 CLI 参数
    let cli = Cli::parse();
    
    // 初始化日志
    let log_level = cli.log_level.as_str();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level))
        .init();
    
    // 如果请求列出模型
    if cli.list_models {
        let mut config = Config::load()?;
        config.update_from_cli(
            cli.api_key.clone(),
            cli.base_url.clone(),
            None,
            None,
            None,
            None,
        );
        
        let api_client = api::ApiClient::new(config.api_key.clone(), config.base_url.clone())?;
        match api_client.list_models().await {
            Ok(models) => {
                println!("可用模型:");
                for model in models {
                    println!("  - {}", model);
                }
            }
            Err(e) => {
                eprintln!("❌ 获取模型列表失败: {}", e);
            }
        }
        return Ok(());
    }
    
    // 加载配置
    let mut config = Config::load()?;
    
    // 从 CLI 参数更新配置
    config.update_from_cli(
        cli.api_key.clone(),
        cli.base_url.clone(),
        cli.model.clone(),
        cli.temperature,
        cli.max_tokens,
        Some(cli.log_level.clone()),
    );
    
    // 打印配置信息
    config.print();
    
    // 运行交互式聊天
    run_interactive_chat(config, cli.stream).await?;
    
    Ok(())
}
