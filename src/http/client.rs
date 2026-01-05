use reqwest::Client;
use std::time::Duration;
use tokio_stream::StreamExt;

pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("rust-ai/0.1.0")
            .build()?;
        Ok(Self { client })
    }
    
    pub async fn post(
        &self,
        url: &str,
        headers: Vec<(&str, &str)>,
        body: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut request = self.client.post(url);
        
        for (key, value) in headers {
            request = request.header(key, value);
        }
        
        let response = request.body(body.to_string()).send().await?;
        
        // 检查 HTTP 状态码
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(format!("HTTP 错误 {}: {}", status, text).into());
        }
        
        let text = response.text().await?;
        Ok(text)
    }
    
    /// 流式 POST 请求
    pub async fn post_stream(
        &self,
        url: &str,
        headers: Vec<(&str, &str)>,
        body: &str,
    ) -> Result<impl tokio_stream::Stream<Item = Result<String, reqwest::Error>>, Box<dyn std::error::Error>> {
        let mut request = self.client.post(url);
        
        for (key, value) in headers {
            request = request.header(key, value);
        }
        
        let response = request.body(body.to_string()).send().await?;
        
        // 检查 HTTP 状态码
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(format!("HTTP 错误 {}: {}", status, text).into());
        }
        
        let stream = response.bytes_stream();
        let text_stream = stream.map(|chunk_result| {
            chunk_result
                .map(|chunk| String::from_utf8_lossy(&chunk).to_string())
                .map_err(|e| reqwest::Error::from(e))
        });
        
        Ok(text_stream)
    }
    
    pub async fn get(
        &self,
        url: &str,
        headers: Vec<(&str, &str)>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut request = self.client.get(url);
        
        for (key, value) in headers {
            request = request.header(key, value);
        }
        
        let response = request.send().await?;
        let text = response.text().await?;
        Ok(text)
    }
}

