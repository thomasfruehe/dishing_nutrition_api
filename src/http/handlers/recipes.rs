use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::{Recipe, RecipeInstruction};

#[laravel::input(fills = Recipe)]
#[validate(authenticated)]
pub struct StoreRecipe {
    #[validate(required, unique(Recipe::name))]
    pub name: String,
    #[validate(required)]
    pub description: String,
    pub servings: i32,
    pub time_estimate: i32,
    pub feature_image: Option<String>,
    pub video_id: Option<u64>,
}

#[laravel::input(fills = Recipe)]
#[validate(authenticated)]
pub struct UpdateRecipe {
    pub name: Sometimes<String>,
    pub description: Sometimes<String>,
    pub servings: Sometimes<i32>,
    pub time_estimate: Sometimes<i32>,
    pub feature_image: Sometimes<Option<String>>,
    pub video_id: Sometimes<Option<u64>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct InstructionItem {
    #[validate(required)]
    pub instruction: String,
    pub order: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateInstructions {
    #[validate(required)]
    pub instructions: Vec<InstructionItem>,
}

#[laravel::query]
pub struct RecipeFilters {
    pub name: Option<String>,
    pub sortby: Option<String>,
}

pub async fn index(Query(filters): Query<RecipeFilters>) -> laravel::Result<Json<Paginator<Recipe>>> {
    let mut query = Recipe::query().with((Recipe::ingredients, Recipe::instructions, Recipe::tags));

    if let Some(ref name) = filters.name {
        query = query.filter(Recipe::name.like(format!("%{name}%")));
    }

    if let Some(ref sortby) = filters.sortby {
        match sortby.as_str() {
            "name" => query = query.order_by(Recipe::name),
            _ => query = query.order_by(Recipe::created_at.desc()),
        }
    } else {
        query = query.order_by(Recipe::created_at.desc());
    }

    let recipes = query.order_by(Recipe::id.desc()).paginate(25).await?;

    Ok(Json(recipes))
}

pub async fn store(Valid(input): Valid<StoreRecipe>) -> laravel::Result<Json<Recipe>> {
    let recipe = create!(Recipe { ..input }).await?;

    Ok(Json(recipe))
}

pub async fn show(mut recipe: Recipe) -> laravel::Result<Json<Recipe>> {
    recipe
        .load((Recipe::ingredients, Recipe::instructions, Recipe::tags))
        .await?;

    Ok(Json(recipe))
}

pub async fn update(mut recipe: Recipe, Valid(input): Valid<UpdateRecipe>) -> laravel::Result<Json<Recipe>> {
    update!(recipe { ..input }).await?;

    recipe
        .load((Recipe::ingredients, Recipe::instructions, Recipe::tags))
        .await?;

    Ok(Json(recipe))
}

pub async fn show_instructions(recipe: Recipe) -> laravel::Result<Json<Vec<RecipeInstruction>>> {
    let instructions = recipe.instructions().order_by(RecipeInstruction::order).get().await?;

    Ok(Json(instructions))
}

pub async fn update_instructions(
    recipe: Recipe,
    Valid(input): Valid<UpdateInstructions>,
) -> laravel::Result<Json<Vec<RecipeInstruction>>> {
    recipe.instructions().delete().await?;

    for item in &input.instructions {
        create!(recipe.instructions() {
            instruction: &item.instruction,
            order: item.order,
        })
        .await?;
    }

    let instructions = recipe.instructions().order_by(RecipeInstruction::order).get().await?;

    Ok(Json(instructions))
}
