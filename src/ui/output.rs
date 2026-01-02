use crate::models::chat::ChatMessage;

pub fn format_message(message: &ChatMessage) -> String {
    match message.role.as_str() {
        "user" => format!("👤 你: {}", message.content),
        "assistant" => format!("🤖 AI: {}", message.content),
        "system" => format!("⚙️  系统: {}", message.content),
        _ => format!("[{}]: {}", message.role, message.content),
    }
}

pub fn print_separator() {
    println!("{}", "=".repeat(50));
}

pub fn print_history_header() {
    print_separator();
    println!("对话历史");
    print_separator();
}

