use crate::http::{HttpClient, RequestBuilder};
use crate::models::chat::{ChatRequest, ChatResponse};
use crate::api::endpoints::Endpoints;
use crate::api::error::{ApiError, ApiResult, ErrorResponse};
use serde::Deserialize;
use serde_json;

pub struct ApiClient {
    http_client: HttpClient,
    api_key: String,
    base_url: String,
}

impl ApiClient {
    pub fn new(api_key: String, base_url: String) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new()
                .map_err(|e| ApiError::HttpError(e.to_string()))?,
            api_key,
            base_url,
        })
    }
    
    pub async fn chat(&self, request: ChatRequest) -> ApiResult<ChatResponse> {
        let url = Endpoints::chat_completions(&self.base_url);
        
        log::debug!("请求 URL: {}", url);
        
        let body = serde_json::to_string(&request)
            .map_err(|e| ApiError::ParseError(e.to_string()))?;
        
        let header_vec = RequestBuilder::new()
            .json_content_type()
            .authorization(&self.api_key)
            .build();
        
        let headers: Vec<(&str, &str)> = header_vec.iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        
        let response_text = self.http_client.post(&url, headers, &body)
            .await
            .map_err(|e| ApiError::HttpError(e.to_string()))?;
        
        // 尝试解析响应
        match serde_json::from_str::<ChatResponse>(&response_text) {
            Ok(response) => Ok(response),
            Err(_) => {
                // 尝试解析为错误响应
                match serde_json::from_str::<ErrorResponse>(&response_text) {
                    Ok(error_resp) => Err(ApiError::ApiError(error_resp.error.message)),
                    Err(e) => Err(ApiError::ParseError(format!("无法解析响应: {}", e))),
                }
            }
        }
    }
    
    /// 获取可用模型列表
    pub async fn list_models(&self) -> ApiResult<Vec<String>> {
        let url = Endpoints::models(&self.base_url);
        
        let header_vec = RequestBuilder::new()
            .authorization(&self.api_key)
            .build();
        
        let headers: Vec<(&str, &str)> = header_vec.iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        
        let response_text = self.http_client.get(&url, headers)
            .await
            .map_err(|e| ApiError::HttpError(e.to_string()))?;
        
        #[derive(Deserialize)]
        struct ModelList {
            data: Vec<ModelInfo>,
        }
        
        #[derive(Deserialize)]
        struct ModelInfo {
            id: String,
        }
        
        let model_list: ModelList = serde_json::from_str(&response_text)
            .map_err(|e| ApiError::ParseError(format!("解析模型列表失败: {}", e)))?;
        
        Ok(model_list.data.into_iter().map(|m| m.id).collect())
    }
    
    /// 流式聊天请求
    pub async fn chat_stream(
        &self,
        request: ChatRequest,
    ) -> ApiResult<impl tokio_stream::Stream<Item = Result<crate::models::stream::StreamEvent, ApiError>>> {
        use crate::models::stream::{StreamChunk, StreamEvent};
        use tokio_stream::StreamExt;
        
        let url = Endpoints::chat_completions(&self.base_url);
        
        log::debug!("流式请求 URL: {}", url);
        
        let body = serde_json::to_string(&request)
            .map_err(|e| ApiError::ParseError(e.to_string()))?;
        
        let header_vec = RequestBuilder::new()
            .json_content_type()
            .authorization(&self.api_key)
            .build();
        
        let headers: Vec<(&str, &str)> = header_vec.iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        
        let stream = self.http_client.post_stream(&url, headers, &body)
            .await
            .map_err(|e| ApiError::HttpError(e.to_string()))?;
        
        // 解析流式响应
        let event_stream = stream.map(|chunk_result| {
            match chunk_result {
                Ok(chunk_text) => {
                    // 解析 SSE 格式的数据
                    for line in chunk_text.lines() {
                        if line.starts_with("data: ") {
                            let data = &line[6..];
                            if data == "[DONE]" {
                                return Ok(StreamEvent::Done);
                            }
                            
                            match serde_json::from_str::<StreamChunk>(data) {
                                Ok(chunk) => {
                                    if let Some(choice) = chunk.choices.first() {
                                        if let Some(content) = &choice.delta.content {
                                            return Ok(StreamEvent::Content(content.clone()));
                                        }
                                        if choice.finish_reason.is_some() {
                                            return Ok(StreamEvent::Done);
                                        }
                                    }
                                }
                                Err(e) => {
                                    log::warn!("解析流式数据失败: {}", e);
                                }
                            }
                        }
                    }
                    Ok(StreamEvent::Content(String::new()))
                }
                Err(e) => Err(ApiError::HttpError(e.to_string())),
            }
        });
        
        Ok(event_stream)
    }
}

