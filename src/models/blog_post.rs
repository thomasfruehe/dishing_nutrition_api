use laravel::model::{BelongsTo, MorphToMany, model};
use laravel::time::Timestamp;

use crate::models::User;
use crate::models::tag::{Tag, Tagging};

#[model]
pub struct BlogPost {
    pub id: u64,
    pub title: String,
    pub subtitle: Option<String>,
    pub description: String,
    pub feature_image: Option<String>,
    pub content_html: Option<String>,
    pub content_json: Option<serde_json::Value>,
    pub author_id: Option<u64>,
    #[default]
    pub views: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "author_id")]
    pub author: BelongsTo<Option<User>>,
    #[morph_to_many(Tagging::taggable)]
    pub tags: MorphToMany<Tag>,
}
