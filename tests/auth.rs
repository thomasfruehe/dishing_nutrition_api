use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

// -- Registration --

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    let _mail = laravel::mail::fake();

    app.post("/api/auth/register")
        .json(json!({
            "name": "Jane Doe",
            "email": "jane@example.com",
            "password": "Password123!",
            "password_confirmation": "Password123!",
        }))
        .await
        .assert_ok()
        .assert_json_path("user.name", json!("Jane Doe"))
        .assert_json_path("user.email", json!("jane@example.com"));

    app.assert_database_has("users", json!({ "email": "jane@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn registration_requires_all_fields(app: Application) -> laravel::Result<()> {
    app.post("/api/auth/register")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "email", "password"]);

    Ok(())
}

#[laravel::test]
async fn registration_requires_unique_email(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/api/auth/register")
        .json(json!({
            "name": "Someone",
            "email": "taken@example.com",
            "password": "Password123!",
            "password_confirmation": "Password123!",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn registration_requires_password_confirmation(app: Application) -> laravel::Result<()> {
    app.post("/api/auth/register")
        .json(json!({
            "name": "Jane",
            "email": "jane@example.com",
            "password": "Password123!",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    Ok(())
}

// -- Login --

#[laravel::test]
async fn users_can_login_with_valid_credentials(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "user@example.com" }).await?;

    app.post("/api/auth/login")
        .json(json!({
            "email": "user@example.com",
            "password": "password",
        }))
        .await
        .assert_ok()
        .assert_json_path("message", json!("Logged in"));

    Ok(())
}

#[laravel::test]
async fn login_fails_with_invalid_credentials(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "user@example.com" }).await?;

    app.post("/api/auth/login")
        .json(json!({
            "email": "user@example.com",
            "password": "wrong-password",
        }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn login_requires_email_and_password(app: Application) -> laravel::Result<()> {
    app.post("/api/auth/login")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email", "password"]);

    Ok(())
}

// -- Logout --

#[laravel::test]
async fn authenticated_users_can_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/auth/logout")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("message", json!("Logged out"));

    Ok(())
}

#[laravel::test]
async fn guests_cannot_logout(app: Application) -> laravel::Result<()> {
    app.post("/api/auth/logout").json(json!({})).await.assert_unauthorized();

    Ok(())
}

// -- User profile --

#[laravel::test]
async fn authenticated_users_can_get_their_profile(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "me@example.com" }).await?;

    app.get("/api/user")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("email", json!("me@example.com"));

    Ok(())
}

#[laravel::test]
async fn guests_cannot_access_user_profile(app: Application) -> laravel::Result<()> {
    app.get("/api/user").await.assert_unauthorized();

    Ok(())
}

// -- Forgot Password --

#[laravel::test]
async fn users_can_request_password_reset_link(app: Application) -> laravel::Result<()> {
    let _mail = laravel::mail::fake();
    create!(User::factory() { email: "user@example.com" }).await?;

    app.post("/api/auth/forgot-password")
        .json(json!({ "email": "user@example.com" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn forgot_password_requires_email(app: Application) -> laravel::Result<()> {
    app.post("/api/auth/forgot-password")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    Ok(())
}

// -- Email Verification --

#[laravel::test]
async fn authenticated_users_can_resend_verification_email(app: Application) -> laravel::Result<()> {
    let _mail = laravel::mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/api/auth/email/verification-notification")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("status", json!("verification-link-sent"));

    Ok(())
}

#[laravel::test]
async fn guests_cannot_resend_verification_email(app: Application) -> laravel::Result<()> {
    app.post("/api/auth/email/verification-notification")
        .json(json!({}))
        .await
        .assert_unauthorized();

    Ok(())
}
