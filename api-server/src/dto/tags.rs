use crate::db::models::{Tag, TagWithUsage};
use serde::{Deserialize, Serialize};

/// Response DTO for Tag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagResponse {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub is_system: bool,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Tag> for TagResponse {
    fn from(tag: Tag) -> Self {
        Self {
            id: tag.id,
            name: tag.name,
            color: tag.color,
            is_system: tag.is_system,
            is_active: tag.is_active,
            created_at: tag.created_at.to_rfc3339(),
            updated_at: tag.updated_at.to_rfc3339(),
        }
    }
}

/// Response DTO for Tag with usage count
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagWithUsageResponse {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub is_system: bool,
    pub is_active: bool,
    pub usage_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl From<TagWithUsage> for TagWithUsageResponse {
    fn from(tag: TagWithUsage) -> Self {
        Self {
            id: tag.id,
            name: tag.name,
            color: tag.color,
            is_system: tag.is_system,
            is_active: tag.is_active,
            usage_count: tag.usage_count,
            created_at: tag.created_at.to_rfc3339(),
            updated_at: tag.updated_at.to_rfc3339(),
        }
    }
}

/// Request DTO for creating Tag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTagRequest {
    pub name: String,
    pub color: String,
}

/// Request DTO for bulk creating Tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkCreateTagRequest {
    pub items: Vec<CreateTagRequest>,
}

/// Request DTO for updating Tag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTagRequest {
    pub name: Option<String>,
    pub color: Option<String>,
    pub is_active: Option<bool>,
}

/// Request DTO for bulk deleting Tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteTagsRequest {
    pub ids: Vec<i64>,
}

/// Request DTO for setting product unit tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetProductUnitTagsRequest {
    pub tag_ids: Vec<i64>,
}
