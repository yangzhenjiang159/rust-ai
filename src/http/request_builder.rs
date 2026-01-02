pub struct RequestBuilder {
    headers: Vec<(String, String)>,
}

impl RequestBuilder {
    pub fn new() -> Self {
        Self {
            headers: Vec::new(),
        }
    }
    
    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.push((key.to_string(), value.to_string()));
        self
    }
    
    pub fn json_content_type(mut self) -> Self {
        self.headers.push(("Content-Type".to_string(), "application/json".to_string()));
        self
    }
    
    pub fn authorization(mut self, token: &str) -> Self {
        self.headers.push(("Authorization".to_string(), format!("Bearer {}", token)));
        self
    }
    
    pub fn build(self) -> Vec<(String, String)> {
        self.headers
    }
    
    pub fn build_ref(&self) -> Vec<(&str, &str)> {
        self.headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
    }
}

impl Default for RequestBuilder {
    fn default() -> Self {
        Self::new()
    }
}

