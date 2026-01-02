mod config;
mod http;
mod api;
mod models;
mod chat;
mod ui;

use config::Config;
use ui::run_interactive_chat;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 加载配置
    let config = Config::load()?;
    
    // 运行交互式聊天
    run_interactive_chat(config).await?;
    
    Ok(())
}

