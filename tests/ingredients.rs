use app::models::{Ingredient, User};
use laravel::model::create;
use laravel::testing::prelude::*;

// -- Index --

#[laravel::test]
async fn guests_can_list_ingredients(app: Application) -> laravel::Result<()> {
    create!(Ingredient { name: "Tomato" }).await?;

    app.get("/api/ingredients")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Tomato"));

    Ok(())
}

#[laravel::test]
async fn ingredients_can_be_filtered_by_name(app: Application) -> laravel::Result<()> {
    create!(Ingredient { name: "Tomato" }).await?;
    create!(Ingredient { name: "Basil" }).await?;

    app.get("/api/ingredients?name=Tom")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Tomato"))
        .assert_json_missing_path("data[1]");

    Ok(())
}

#[laravel::test]
async fn ingredients_can_be_sorted_by_name(app: Application) -> laravel::Result<()> {
    create!(Ingredient { name: "Zucchini" }).await?;
    create!(Ingredient { name: "Avocado" }).await?;

    app.get("/api/ingredients?sortby=name")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Avocado"));

    Ok(())
}

// -- Show --

#[laravel::test]
async fn guests_can_view_an_ingredient(app: Application) -> laravel::Result<()> {
    let ingredient = create!(Ingredient { name: "Garlic" }).await?;

    app.get(format!("/api/ingredients/{}", ingredient.id))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Garlic"));

    Ok(())
}

// -- Store --

#[laravel::test]
async fn guests_cannot_create_ingredients(app: Application) -> laravel::Result<()> {
    app.post("/api/ingredients")
        .json(json!({ "name": "Salt" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_create_ingredients(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/ingredients")
        .acting_as(&user)
        .json(json!({ "name": "Salt" }))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Salt"));

    app.assert_database_has("ingredients", json!({ "name": "Salt" })).await;

    Ok(())
}

#[laravel::test]
async fn creating_an_ingredient_requires_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/ingredients")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn creating_an_ingredient_requires_a_unique_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Ingredient { name: "Salt" }).await?;

    app.post("/api/ingredients")
        .acting_as(&user)
        .json(json!({ "name": "Salt" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}

// -- Update --

#[laravel::test]
async fn guests_cannot_update_ingredients(app: Application) -> laravel::Result<()> {
    let ingredient = create!(Ingredient { name: "Salt" }).await?;

    app.post(format!("/api/ingredients/{}", ingredient.id))
        .json(json!({ "name": "Sea Salt" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_ingredients(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let ingredient = create!(Ingredient { name: "Salt" }).await?;

    app.post(format!("/api/ingredients/{}", ingredient.id))
        .acting_as(&user)
        .json(json!({ "name": "Sea Salt" }))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Sea Salt"));

    Ok(())
}
