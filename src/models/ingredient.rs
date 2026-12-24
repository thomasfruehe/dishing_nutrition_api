use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::Allergen;
use crate::models::IngredientRecipe;
use crate::models::Recipe;

#[model]
pub struct Ingredient {
    pub id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(table = "allergens_ingredients")]
    pub allergens: BelongsToMany<Allergen>,
    #[belongs_to_many]
    pub recipes: BelongsToMany<Recipe, IngredientRecipe>,
}
