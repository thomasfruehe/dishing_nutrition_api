use app::models::{Recipe, User};
use laravel::model::create;
use laravel::testing::prelude::*;

// -- Index --

#[laravel::test]
async fn guests_can_list_recipes(app: Application) -> laravel::Result<()> {
    create!(Recipe {
        name: "Pasta Carbonara",
        description: "Classic Italian pasta",
        servings: 4,
        time_estimate: 30,
    })
    .await?;

    app.get("/api/recipes")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Pasta Carbonara"));

    Ok(())
}

#[laravel::test]
async fn recipes_can_be_filtered_by_name(app: Application) -> laravel::Result<()> {
    create!(Recipe {
        name: "Pasta Carbonara",
        description: "Italian"
    })
    .await?;
    create!(Recipe {
        name: "Chicken Tikka",
        description: "Indian"
    })
    .await?;

    app.get("/api/recipes?name=Pasta")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Pasta Carbonara"))
        .assert_json_missing_path("data[1]");

    Ok(())
}

#[laravel::test]
async fn recipes_can_be_sorted_by_name(app: Application) -> laravel::Result<()> {
    create!(Recipe {
        name: "Zucchini Soup",
        description: "Veggie"
    })
    .await?;
    create!(Recipe {
        name: "Apple Pie",
        description: "Dessert"
    })
    .await?;

    app.get("/api/recipes?sortby=name")
        .await
        .assert_ok()
        .assert_json_path("data[0].name", json!("Apple Pie"));

    Ok(())
}

// -- Show --

#[laravel::test]
async fn guests_can_view_a_recipe(app: Application) -> laravel::Result<()> {
    let recipe = create!(Recipe {
        name: "Pasta Carbonara",
        description: "Classic Italian pasta",
        servings: 4,
        time_estimate: 30,
    })
    .await?;

    app.get(format!("/api/recipes/{}", recipe.id))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Pasta Carbonara"))
        .assert_json_path("servings", json!(4));

    Ok(())
}

// -- Store --

#[laravel::test]
async fn guests_cannot_create_recipes(app: Application) -> laravel::Result<()> {
    app.post("/api/recipes")
        .json(json!({
            "name": "New Recipe",
            "description": "A test recipe",
            "servings": 2,
            "time_estimate": 15,
        }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_create_recipes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/recipes")
        .acting_as(&user)
        .json(json!({
            "name": "New Recipe",
            "description": "A test recipe",
            "servings": 2,
            "time_estimate": 15,
        }))
        .await
        .assert_ok()
        .assert_json_path("name", json!("New Recipe"))
        .assert_json_path("servings", json!(2));

    app.assert_database_has("recipes", json!({ "name": "New Recipe" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_recipe_requires_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/recipes")
        .acting_as(&user)
        .json(json!({
            "description": "A test recipe",
            "servings": 2,
            "time_estimate": 15,
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn creating_a_recipe_requires_a_unique_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Recipe {
        name: "Existing Recipe",
        description: "Already here"
    })
    .await?;

    app.post("/api/recipes")
        .acting_as(&user)
        .json(json!({
            "name": "Existing Recipe",
            "description": "Duplicate",
            "servings": 2,
            "time_estimate": 15,
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}

// -- Update --

#[laravel::test]
async fn guests_cannot_update_recipes(app: Application) -> laravel::Result<()> {
    let recipe = create!(Recipe {
        name: "Old Name",
        description: "Desc"
    })
    .await?;

    app.post(format!("/api/recipes/{}", recipe.id))
        .json(json!({ "name": "New Name" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_recipes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let recipe = create!(Recipe {
        name: "Old Name",
        description: "Desc"
    })
    .await?;

    app.post(format!("/api/recipes/{}", recipe.id))
        .acting_as(&user)
        .json(json!({ "name": "Updated Name" }))
        .await
        .assert_ok()
        .assert_json_path("name", json!("Updated Name"));

    Ok(())
}

// -- Instructions --

#[laravel::test]
async fn guests_can_view_recipe_instructions(app: Application) -> laravel::Result<()> {
    let recipe = create!(Recipe {
        name: "Test",
        description: "Desc"
    })
    .await?;
    create!(recipe.instructions() { instruction: "Boil water", order: 1 }).await?;
    create!(recipe.instructions() { instruction: "Add pasta", order: 2 }).await?;

    app.get(format!("/api/recipes/{}/instructions", recipe.id))
        .await
        .assert_ok()
        .assert_json_path("[0].instruction", json!("Boil water"))
        .assert_json_path("[1].instruction", json!("Add pasta"));

    Ok(())
}

#[laravel::test]
async fn guests_cannot_update_recipe_instructions(app: Application) -> laravel::Result<()> {
    let recipe = create!(Recipe {
        name: "Test",
        description: "Desc"
    })
    .await?;

    app.post(format!("/api/recipes/{}/instructions", recipe.id))
        .json(json!({
            "instructions": [
                { "instruction": "Step 1", "order": 1 }
            ]
        }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_recipe_instructions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let recipe = create!(Recipe {
        name: "Test",
        description: "Desc"
    })
    .await?;

    app.post(format!("/api/recipes/{}/instructions", recipe.id))
        .acting_as(&user)
        .json(json!({
            "instructions": [
                { "instruction": "Preheat oven", "order": 1 },
                { "instruction": "Mix ingredients", "order": 2 },
            ]
        }))
        .await
        .assert_ok()
        .assert_json_path("[0].instruction", json!("Preheat oven"))
        .assert_json_path("[1].instruction", json!("Mix ingredients"));

    Ok(())
}

#[laravel::test]
async fn updating_instructions_replaces_existing_ones(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let recipe = create!(Recipe {
        name: "Test",
        description: "Desc"
    })
    .await?;
    create!(recipe.instructions() { instruction: "Old step", order: 1 }).await?;

    app.post(format!("/api/recipes/{}/instructions", recipe.id))
        .acting_as(&user)
        .json(json!({
            "instructions": [
                { "instruction": "New step", "order": 1 },
            ]
        }))
        .await
        .assert_ok();

    app.assert_database_missing("recipe_instructions", json!({ "instruction": "Old step" }))
        .await;
    app.assert_database_has("recipe_instructions", json!({ "instruction": "New step" }))
        .await;

    Ok(())
}
