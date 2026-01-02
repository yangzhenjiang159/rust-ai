use crate::api::ApiClient;
use crate::models::chat::{ChatMessage, ChatRequest};
use crate::chat::history::HistoryManager;
use crate::api::error::ApiResult;

pub struct ChatSession {
    api_client: ApiClient,
    history: HistoryManager,
    model: String,
    temperature: f32,
    max_tokens: u32,
}

impl ChatSession {
    pub fn new(
        api_client: ApiClient,
        model: String,
        temperature: f32,
        max_tokens: u32,
        max_history: usize,
    ) -> Self {
        Self {
            api_client,
            history: HistoryManager::new(max_history),
            model,
            temperature,
            max_tokens,
        }
    }
    
    pub fn add_system_message(&mut self, content: impl Into<String>) {
        self.history.add_message(ChatMessage::system(content));
    }
    
    pub async fn send_message(&mut self, user_message: String) -> ApiResult<String> {
        // 添加用户消息
        self.history.add_message(ChatMessage::user(user_message));
        
        // 构建请求
        let request = ChatRequest {
            model: self.model.clone(),
            messages: self.history.get_messages().to_vec(),
            temperature: Some(self.temperature),
            max_tokens: Some(self.max_tokens),
            stream: None,
        };
        
        // 发送请求
        let response = self.api_client.chat(request).await?;
        
        // 提取助手回复
        if let Some(choice) = response.choices.first() {
            let assistant_message = choice.message.content.clone();
            
            // 添加到历史记录
            self.history.add_message(ChatMessage::assistant(&assistant_message));
            
            Ok(assistant_message)
        } else {
            Err(crate::api::error::ApiError::Unknown("未收到有效回复".to_string()))
        }
    }
    
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
    
    pub fn get_history(&self) -> &[ChatMessage] {
        self.history.get_messages()
    }
}

