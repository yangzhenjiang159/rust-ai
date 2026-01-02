use crate::config::Config;
use crate::api::ApiClient;
use crate::chat::ChatSession;
use crate::ui::output::{format_message, print_history_header, print_separator};
use std::io::{self, Write};

pub async fn run_interactive_chat(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    // 创建 API 客户端
    let api_client = ApiClient::new(config.api_key.clone(), config.base_url.clone())?;
    
    // 创建聊天会话
    let mut session = ChatSession::new(
        api_client,
        config.model.clone(),
        config.temperature,
        config.max_tokens,
        20, // 最大历史记录数
    );
    
    // 可选：添加系统消息
    session.add_system_message("你是一个有用的AI助手。");
    
    println!("{}", "=".repeat(50));
    println!("🚀 Rust AI 聊天客户端");
    println!("{}", "=".repeat(50));
    println!("命令:");
    println!("  - 输入消息进行对话");
    println!("  - 'quit' 或 'exit': 退出程序");
    println!("  - 'clear': 清空对话历史");
    println!("  - 'history': 查看对话历史");
    println!("{}", "=".repeat(50));
    println!();
    
    loop {
        print!("你: ");
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        
        match input {
            "quit" | "exit" => {
                println!("\n👋 再见！");
                break;
            }
            "clear" => {
                session.clear_history();
                println!("✅ 历史记录已清空\n");
            }
            "history" => {
                print_history_header();
                for msg in session.get_history() {
                    println!("{}", format_message(msg));
                }
                print_separator();
                println!();
            }
            "" => continue,
            _ => {
                print!("AI: ");
                io::stdout().flush()?;
                
                match session.send_message(input.to_string()).await {
                    Ok(response) => println!("{}\n", response),
                    Err(e) => println!("❌ 错误: {}\n", e),
                }
            }
        }
    }
    
    Ok(())
}

