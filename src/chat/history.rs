use crate::models::chat::ChatMessage;

pub struct HistoryManager {
    messages: Vec<ChatMessage>,
    max_history: usize,
}

impl HistoryManager {
    pub fn new(max_history: usize) -> Self {
        Self {
            messages: Vec::new(),
            max_history,
        }
    }
    
    pub fn add_message(&mut self, message: ChatMessage) {
        self.messages.push(message);
        
        // 如果超过最大历史记录数，移除最旧的消息（保留 system 消息）
        if self.messages.len() > self.max_history {
            // 找到第一个非 system 消息
            if let Some(pos) = self.messages.iter().position(|m| m.role != "system") {
                self.messages.remove(pos);
            }
        }
    }
    
    pub fn get_messages(&self) -> &[ChatMessage] {
        &self.messages
    }
    
    pub fn clear(&mut self) {
        // 保留 system 消息
        self.messages.retain(|m| m.role == "system");
    }
    
    pub fn clear_all(&mut self) {
        self.messages.clear();
    }
    
    pub fn len(&self) -> usize {
        self.messages.len()
    }
    
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
}

