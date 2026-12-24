use laravel::auth::{Auth, Authenticated, EmailVerification, Passwords};
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn sign_up(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<SignUp>,
) -> laravel::Result<Json<serde_json::Value>> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;
    verification.send_link(&user).await?;

    Ok(Json(json!({ "user": user })))
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Json<serde_json::Value>> {
    auth.attempt(&form.email, &form.password).await?;

    Ok(Json(json!({ "message": "Logged in" })))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Json<serde_json::Value>> {
    auth.logout().await?;

    Ok(Json(json!({ "message": "Logged out" })))
}

pub async fn forgot_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Json<serde_json::Value>> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Json(json!({ "status": "We have emailed your password reset link." })))
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Json<serde_json::Value>> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Json(json!({ "status": "Your password has been reset." })))
}

#[laravel::auth::page(verify_email)]
pub async fn verify_email(verification: EmailVerification<User>) -> laravel::Result<Json<serde_json::Value>> {
    verification.verify().await?;

    Ok(Json(json!({ "status": "Email verified" })))
}

pub async fn send_verification(
    user: Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Json<serde_json::Value>> {
    verification.send_link(&user).await?;

    Ok(Json(json!({ "status": "verification-link-sent" })))
}
