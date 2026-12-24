#[derive(Debug, Clone)]
pub struct CreateCustomEndpointUseCaseRequest {
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
}
