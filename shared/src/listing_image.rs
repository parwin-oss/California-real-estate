use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListingImage {
    pub id: i64,
    pub path: String,
    pub thumbnail_path: String,
    pub room: String,
    pub caption: String,
    pub width: i32,
    pub height: i32,
    pub position: i32,
    pub is_cover: bool,
}
