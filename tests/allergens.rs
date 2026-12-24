use app::models::{Allergen, User};
use laravel::model::create;
use laravel::testing::prelude::*;

// -- Index --

#[laravel::test]
async fn guests_can_list_allergens(app: Application) -> laravel::Result<()> {
    create!(Allergen { name: "Peanuts" }).await?;

    app.get("/api/allergens")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Peanuts"));

    Ok(())
}

#[laravel::test]
async fn allergens_can_be_filtered_by_name(app: Application) -> laravel::Result<()> {
    create!(Allergen { name: "Peanuts" }).await?;
    create!(Allergen { name: "Gluten" }).await?;

    app.get("/api/allergens?name=Pea")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Peanuts"))
        .assert_json_missing_path("data[1]");

    Ok(())
}

// -- Show --

#[laravel::test]
async fn guests_can_view_an_allergen(app: Application) -> laravel::Result<()> {
    let allergen = create!(Allergen { name: "Dairy" }).await?;

    app.get(format!("/api/allergens/{}", allergen.id))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Dairy"));

    Ok(())
}

// -- Store --

#[laravel::test]
async fn guests_cannot_create_allergens(app: Application) -> laravel::Result<()> {
    app.post("/api/allergens")
        .json(json!({ "name": "Soy" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_create_allergens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/allergens")
        .acting_as(&user)
        .json(json!({ "name": "Soy" }))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Soy"));

    app.assert_database_has("allergens", json!({ "name": "Soy" })).await;

    Ok(())
}

#[laravel::test]
async fn creating_an_allergen_requires_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/allergens")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn creating_an_allergen_requires_a_unique_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Allergen { name: "Soy" }).await?;

    app.post("/api/allergens")
        .acting_as(&user)
        .json(json!({ "name": "Soy" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}

// -- Update --

#[laravel::test]
async fn guests_cannot_update_allergens(app: Application) -> laravel::Result<()> {
    let allergen = create!(Allergen { name: "Soy" }).await?;

    app.post(format!("/api/allergens/{}", allergen.id))
        .json(json!({ "name": "Soy Beans" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_allergens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let allergen = create!(Allergen { name: "Soy" }).await?;

    app.post(format!("/api/allergens/{}", allergen.id))
        .acting_as(&user)
        .json(json!({ "name": "Soy Beans" }))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Soy Beans"));

    Ok(())
}
