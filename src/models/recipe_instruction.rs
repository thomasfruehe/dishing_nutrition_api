use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Recipe;

#[model]
pub struct RecipeInstruction {
    pub id: u64,
    pub instruction: String,
    pub recipe_id: u64,
    #[default]
    pub order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub recipe: BelongsTo<Recipe>,
}
