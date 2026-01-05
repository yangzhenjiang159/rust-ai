use crate::api::ApiClient;
use crate::models::chat::{ChatMessage, ChatRequest};
use crate::models::stream::StreamEvent;
use crate::chat::history::HistoryManager;
use crate::api::error::ApiResult;
use tokio_stream::StreamExt;

pub struct ChatSession {
    api_client: ApiClient,
    pub(crate) history: HistoryManager,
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
            stream: Some(false),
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
    
    /// 流式发送消息
    pub async fn send_message_stream(
        &mut self,
        user_message: String,
    ) -> ApiResult<impl tokio_stream::Stream<Item = Result<String, crate::api::error::ApiError>>> {
        // 添加用户消息
        self.history.add_message(ChatMessage::user(user_message));
        
        // 构建请求
        let request = ChatRequest {
            model: self.model.clone(),
            messages: self.history.get_messages().to_vec(),
            temperature: Some(self.temperature),
            max_tokens: Some(self.max_tokens),
            stream: Some(true),
        };
        
        // 获取流式响应
        let stream = self.api_client.chat_stream(request).await?;
        
        // 转换为内容流
        let mut full_content = String::new();
        let content_stream = stream.map(move |event_result| {
            match event_result {
                Ok(StreamEvent::Content(content)) => {
                    full_content.push_str(&content);
                    Ok(content)
                }
                Ok(StreamEvent::Done) => {
                    // 将完整内容添加到历史记录
                    // 注意：这里需要在外部处理，因为我们在闭包中
                    Ok(String::new())
                }
                Ok(StreamEvent::Error(err)) => Err(crate::api::error::ApiError::ApiError(err)),
                Err(e) => Err(e),
            }
        });
        
        Ok(content_stream)
    }
    
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
    
    pub fn get_history(&self) -> &[ChatMessage] {
        self.history.get_messages()
    }
    
    pub fn set_model(&mut self, model: String) {
        self.model = model;
    }
    
    pub fn get_model(&self) -> &str {
        &self.model
    }
}

