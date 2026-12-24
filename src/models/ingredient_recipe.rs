use laravel::model::join_row;
use laravel::time::Timestamp;

#[join_row(table = "ingredients_recipes")]
pub struct IngredientRecipe {
    pub measurement_unit_id: u64,
    pub order: i32,
    pub quantity: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
