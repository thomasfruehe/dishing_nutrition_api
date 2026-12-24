use app::models::{BlogPost, User};
use laravel::model::create;
use laravel::testing::prelude::*;

// -- Index --

#[laravel::test]
async fn guests_can_list_blog_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(BlogPost {
        title: "First Post",
        description: "A blog post",
        author: &user,
    })
    .await?;

    app.get("/api/blogs")
        .await
        .assert_ok()
        .assert_json_path("data[0].title", json!("First Post"));

    Ok(())
}

#[laravel::test]
async fn blog_posts_can_be_filtered_by_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(BlogPost {
        title: "Healthy Eating",
        description: "Tips",
        author: &user
    })
    .await?;
    create!(BlogPost {
        title: "Meal Prep Guide",
        description: "Guide",
        author: &user
    })
    .await?;

    app.get("/api/blogs?title=Healthy")
        .await
        .assert_ok()
        .assert_json_path("data[0].title", json!("Healthy Eating"))
        .assert_json_missing_path("data[1]");

    Ok(())
}

// -- Show --

#[laravel::test]
async fn guests_can_view_a_blog_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(BlogPost {
        title: "My Post",
        description: "Content here",
        author: &user,
    })
    .await?;

    app.get(format!("/api/blogs/{}", post.id))
        .await
        .assert_ok()
        .assert_json_path("title", json!("My Post"));

    Ok(())
}

// -- Store --

#[laravel::test]
async fn guests_cannot_create_blog_posts(app: Application) -> laravel::Result<()> {
    app.post("/api/blogs")
        .json(json!({
            "title": "New Post",
            "description": "Blog content",
        }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_create_blog_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/blogs")
        .acting_as(&user)
        .json(json!({
            "title": "New Post",
            "description": "Blog content",
        }))
        .await
        .assert_ok()
        .assert_json_path("title", json!("New Post"));

    app.assert_database_has("blog_posts", json!({ "title": "New Post" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_blog_post_requires_title_and_description(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/blogs")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title", "description"]);

    Ok(())
}

#[laravel::test]
async fn blog_post_stores_the_authenticated_user_as_author(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/blogs")
        .acting_as(&user)
        .json(json!({
            "title": "My Post",
            "description": "Content",
        }))
        .await
        .assert_ok()
        .assert_json_path("author_id", json!(user.id));

    Ok(())
}

// -- Update --

#[laravel::test]
async fn guests_cannot_update_blog_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(BlogPost {
        title: "Old Title",
        description: "Desc",
        author: &user
    })
    .await?;

    app.post(format!("/api/blogs/{}", post.id))
        .json(json!({ "title": "New Title" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_blog_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(BlogPost {
        title: "Old Title",
        description: "Desc",
        author: &user
    })
    .await?;

    app.post(format!("/api/blogs/{}", post.id))
        .acting_as(&user)
        .json(json!({ "title": "Updated Title" }))
        .await
        .assert_ok()
        .assert_json_path("title", json!("Updated Title"));

    Ok(())
}
