use crate::config::Config;
use crate::api::ApiClient;
use crate::chat::ChatSession;
use crate::ui::output::{format_message, print_history_header, print_separator};
use std::io::{self, Write};
use tokio_stream::StreamExt;

pub async fn run_interactive_chat(config: Config, stream: bool) -> Result<(), Box<dyn std::error::Error>> {
    // 创建 API 客户端
    let api_client = ApiClient::new(config.api_key.clone(), config.base_url.clone())?;
    
    // 创建聊天会话
    let mut session = ChatSession::new(
        api_client,
        config.model.clone(),
        config.temperature,
        config.max_tokens,
        config.max_history.unwrap_or(20),
    );
    
    // 可选：添加系统消息
    session.add_system_message("你是一个有用的AI助手。");
    
    println!("{}", "=".repeat(50));
    println!("🚀 Rust AI 聊天客户端");
    println!("{}", "=".repeat(50));
    println!("当前模型: {}", session.get_model());
    println!("流式响应: {}", if stream { "启用" } else { "禁用" });
    println!("命令:");
    println!("  - 输入消息进行对话");
    println!("  - 'quit' 或 'exit': 退出程序");
    println!("  - 'clear': 清空对话历史");
    println!("  - 'history': 查看对话历史");
    println!("  - 'model <name>': 切换模型");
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
            model_cmd if model_cmd.starts_with("model ") => {
                let model_name = model_cmd.strip_prefix("model ").unwrap_or("").trim();
                if !model_name.is_empty() {
                    session.set_model(model_name.to_string());
                    println!("✅ 模型已切换为: {}\n", session.get_model());
                } else {
                    println!("❌ 请指定模型名称，例如: model gpt-4\n");
                }
            }
            "" => continue,
            _ => {
                print!("AI: ");
                io::stdout().flush()?;
                
                if stream {
                    // 流式响应
                    match session.send_message_stream(input.to_string()).await {
                        Ok(mut stream) => {
                            let mut full_response = String::new();
                            while let Some(result) = stream.next().await {
                                match result {
                                    Ok(chunk) => {
                                        if !chunk.is_empty() {
                                            print!("{}", chunk);
                                            io::stdout().flush()?;
                                            full_response.push_str(&chunk);
                                        }
                                    }
                                    Err(e) => {
                                        println!("\n❌ 错误: {}\n", e);
                                        break;
                                    }
                                }
                            }
                            // 将完整响应添加到历史记录
                            if !full_response.is_empty() {
                                use crate::models::chat::ChatMessage;
                                session.history.add_message(
                                    ChatMessage::assistant(&full_response)
                                );
                            }
                            println!("\n");
                        }
                        Err(e) => println!("❌ 错误: {}\n", e),
                    }
                } else {
                    // 普通响应
                    match session.send_message(input.to_string()).await {
                        Ok(response) => println!("{}\n", response),
                        Err(e) => println!("❌ 错误: {}\n", e),
                    }
                }
            }
        }
    }
    
    Ok(())
}

