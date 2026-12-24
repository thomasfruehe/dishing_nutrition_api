use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::Ingredient;

#[laravel::input(fills = Ingredient)]
#[validate(authenticated)]
pub struct StoreIngredient {
    #[validate(required, unique(Ingredient::name))]
    pub name: String,
}

#[laravel::input(fills = Ingredient)]
#[validate(authenticated)]
pub struct UpdateIngredient {
    pub name: Sometimes<String>,
}

#[laravel::query]
pub struct IngredientFilters {
    pub name: Option<String>,
    pub sortby: Option<String>,
}

pub async fn index(Query(filters): Query<IngredientFilters>) -> laravel::Result<Json<Paginator<Ingredient>>> {
    let mut query = Ingredient::query().with(Ingredient::allergens);

    if let Some(ref name) = filters.name {
        query = query.filter(Ingredient::name.like(format!("%{name}%")));
    }

    if let Some(ref sortby) = filters.sortby {
        match sortby.as_str() {
            "name" => query = query.order_by(Ingredient::name),
            _ => query = query.order_by(Ingredient::created_at.desc()),
        }
    } else {
        query = query.order_by(Ingredient::created_at.desc());
    }

    let ingredients = query.order_by(Ingredient::id.desc()).paginate(25).await?;

    Ok(Json(ingredients))
}

pub async fn store(Valid(input): Valid<StoreIngredient>) -> laravel::Result<Json<Ingredient>> {
    let ingredient = create!(Ingredient { ..input }).await?;

    Ok(Json(ingredient))
}

pub async fn show(mut ingredient: Ingredient) -> laravel::Result<Json<Ingredient>> {
    ingredient.load(Ingredient::allergens).await?;

    Ok(Json(ingredient))
}

pub async fn update(
    mut ingredient: Ingredient,
    Valid(input): Valid<UpdateIngredient>,
) -> laravel::Result<Json<Ingredient>> {
    update!(ingredient { ..input }).await?;

    ingredient.load(Ingredient::allergens).await?;

    Ok(Json(ingredient))
}
