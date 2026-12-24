use laravel::model::{MorphKey, MorphedByMany, join_row, model, morph};
use laravel::time::Timestamp;

use crate::models::{BlogPost, Recipe};

#[morph]
pub enum Taggable {
    Recipe(Recipe),
    BlogPost(BlogPost),
}

#[join_row(table = "taggables")]
pub struct Tagging {
    pub taggable: MorphKey<Taggable>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Tag {
    pub id: u64,
    pub name: String,
    pub color: String,
    pub color_hex: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morphed_by_many(Tagging::taggable)]
    pub recipes: MorphedByMany<Recipe>,
    #[morphed_by_many(Tagging::taggable)]
    pub blog_posts: MorphedByMany<BlogPost>,
}
