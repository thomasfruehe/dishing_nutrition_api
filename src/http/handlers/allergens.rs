use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::Allergen;

#[laravel::input(fills = Allergen)]
#[validate(authenticated)]
pub struct StoreAllergen {
    #[validate(required, unique(Allergen::name))]
    pub name: String,
}

#[laravel::input(fills = Allergen)]
#[validate(authenticated)]
pub struct UpdateAllergen {
    pub name: Sometimes<String>,
}

#[laravel::query]
pub struct AllergenFilters {
    pub name: Option<String>,
    pub sortby: Option<String>,
}

pub async fn index(Query(filters): Query<AllergenFilters>) -> laravel::Result<Json<Paginator<Allergen>>> {
    let mut query = Allergen::query();

    if let Some(ref name) = filters.name {
        query = query.filter(Allergen::name.like(format!("%{name}%")));
    }

    if let Some(ref sortby) = filters.sortby {
        match sortby.as_str() {
            "name" => query = query.order_by(Allergen::name),
            _ => query = query.order_by(Allergen::created_at.desc()),
        }
    } else {
        query = query.order_by(Allergen::created_at.desc());
    }

    let allergens = query.order_by(Allergen::id.desc()).paginate(25).await?;

    Ok(Json(allergens))
}

pub async fn store(Valid(input): Valid<StoreAllergen>) -> laravel::Result<Json<Allergen>> {
    let allergen = create!(Allergen { ..input }).await?;

    Ok(Json(allergen))
}

pub async fn show(allergen: Allergen) -> Json<Allergen> {
    Json(allergen)
}

pub async fn update(mut allergen: Allergen, Valid(input): Valid<UpdateAllergen>) -> laravel::Result<Json<Allergen>> {
    update!(allergen { ..input }).await?;

    Ok(Json(allergen))
}
