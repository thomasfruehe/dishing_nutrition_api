use laravel::model::{BelongsToMany, HasMany, MorphToMany, model};
use laravel::time::Timestamp;

use crate::models::Ingredient;
use crate::models::IngredientRecipe;
use crate::models::RecipeInstruction;
use crate::models::tag::{Tag, Tagging};

#[model]
pub struct Recipe {
    pub id: u64,
    pub name: String,
    pub description: String,
    #[default]
    pub time_estimate: i32,
    #[default]
    pub servings: i32,
    pub feature_image: Option<String>,
    pub video_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub ingredients: BelongsToMany<Ingredient, IngredientRecipe>,
    #[has_many]
    pub instructions: HasMany<RecipeInstruction>,
    #[morph_to_many(Tagging::taggable)]
    pub tags: MorphToMany<Tag>,
}
