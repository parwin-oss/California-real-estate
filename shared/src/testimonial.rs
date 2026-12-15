use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Testimonial {
    pub id: i64,
    pub name: String,
    pub city: Option<String>,
    pub text: String,
    pub rating: Option<i32>,
    pub source: Option<String>,
    pub source_url: Option<String>,
}
