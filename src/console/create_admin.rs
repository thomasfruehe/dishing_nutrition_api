use laravel::console::{Console, command};
use laravel::model::create;
use spatie_permission::HasRoles;

use crate::models::User;

/// Create an admin user.
#[command("make:admin")]
pub async fn create_admin(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("What is the admin's name?").required(true).await?;

    let email = console.ask("What is the admin's email?").required(true).await?;

    let password = console
        .password("Choose a password")
        .required(true)
        .validate(|password: &String| {
            if password.len() >= 8 {
                Ok(())
            } else {
                Err("Password must be at least 8 characters.")
            }
        })
        .await?;

    let user = create!(User {
        name: &name,
        email: &email,
        password: &password,
    })
    .await?;

    user.assign_role("admin").await?;

    console.success(format!("Admin user created with ID {}.", user.id));

    Ok(())
}
