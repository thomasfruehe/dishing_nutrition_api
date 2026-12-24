use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{allergens, auth, blog_posts, ingredients, recipes, users};

pub fn routes(route: &mut Router) {
    route.middleware(Throttle::per_minute(60)).group(|route| {
        // Recipe routes
        route.get("/recipes", recipes::index);
        route.get("/recipes/{recipe}", recipes::show);
        route.get("/recipes/{recipe}/instructions", recipes::show_instructions);

        route.middleware(Authenticate).group(|route| {
            route.post("/recipes", recipes::store);
            route.post("/recipes/{recipe}", recipes::update);
            route.post("/recipes/{recipe}/instructions", recipes::update_instructions);
        });

        // Ingredient routes
        route.get("/ingredients", ingredients::index);
        route.get("/ingredients/{ingredient}", ingredients::show);

        route.middleware(Authenticate).group(|route| {
            route.post("/ingredients", ingredients::store);
            route.post("/ingredients/{ingredient}", ingredients::update);
        });

        // Blog post routes
        route.get("/blogs", blog_posts::index);
        route.get("/blogs/{blog_post}", blog_posts::show);

        route.middleware(Authenticate).group(|route| {
            route.post("/blogs", blog_posts::store);
            route.post("/blogs/{blog_post}", blog_posts::update);
        });

        // Allergen routes (read-only public, write requires auth)
        route.get("/allergens", allergens::index);
        route.get("/allergens/{allergen}", allergens::show);

        route.middleware(Authenticate).group(|route| {
            route.post("/allergens", allergens::store);
            route.post("/allergens/{allergen}", allergens::update);
        });

        // User route
        route.middleware(Authenticate).group(|route| {
            route.get("/user", users::me);
        });

        // Auth routes (guest only)
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.post("/auth/register", auth::sign_up);
            route.post("/auth/login", auth::login);
            route.post("/auth/forgot-password", auth::forgot_password);
            route.post("/auth/reset-password", auth::reset_password);
        });

        // Auth routes (authenticated)
        route.middleware(Authenticate).group(|route| {
            route.get("/auth/verify-email/{id}/{hash}", auth::verify_email);
            route.post("/auth/email/verification-notification", auth::send_verification);
            route.post("/auth/logout", auth::logout);
        });
    }); // end throttle group
}
