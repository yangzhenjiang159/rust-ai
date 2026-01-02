use crate::http::{HttpClient, RequestBuilder};
use crate::models::chat::{ChatRequest, ChatResponse};
use crate::api::endpoints::Endpoints;
use crate::api::error::{ApiError, ApiResult, ErrorResponse};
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
        
        // 调试信息：打印实际请求的 URL
        eprintln!("🌐 请求 URL: {}", url);
        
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
}

