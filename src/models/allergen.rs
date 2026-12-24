use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::Ingredient;

#[model]
pub struct Allergen {
    pub id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(table = "allergens_ingredients")]
    pub ingredients: BelongsToMany<Ingredient>,
}
