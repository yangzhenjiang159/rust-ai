use serde::Deserialize;

#[derive(Debug)]
pub enum ApiError {
    HttpError(String),
    ParseError(String),
    ApiError(String),
    Unknown(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::HttpError(msg) => write!(f, "HTTP 错误: {}", msg),
            ApiError::ParseError(msg) => write!(f, "解析错误: {}", msg),
            ApiError::ApiError(msg) => write!(f, "API 错误: {}", msg),
            ApiError::Unknown(msg) => write!(f, "未知错误: {}", msg),
        }
    }
}

impl std::error::Error for ApiError {}

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug, Deserialize)]
pub struct ErrorResponse {
    pub error: ErrorDetail,
}

#[derive(Debug, Deserialize)]
pub struct ErrorDetail {
    pub message: String,
    #[serde(rename = "type")]
    pub error_type: String,
    pub code: Option<String>,
}

