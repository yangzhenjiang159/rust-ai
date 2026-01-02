pub struct Endpoints;

impl Endpoints {
    /// 构建聊天完成端点 URL
    /// 确保 base_url 格式正确，避免路径重复
    pub fn chat_completions(base_url: &str) -> String {
        let base = base_url.trim_end_matches('/');
        format!("{}/chat/completions", base)
    }
    
    pub fn models(base_url: &str) -> String {
        let base = base_url.trim_end_matches('/');
        format!("{}/models", base)
    }
    
    pub fn embeddings(base_url: &str) -> String {
        let base = base_url.trim_end_matches('/');
        format!("{}/embeddings", base)
    }
}

