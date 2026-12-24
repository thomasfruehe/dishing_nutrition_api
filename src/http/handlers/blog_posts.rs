use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::{BlogPost, User};

#[laravel::input(fills = BlogPost)]
#[validate(authenticated)]
pub struct StoreBlogPost {
    #[validate(required)]
    pub title: String,
    pub subtitle: Option<String>,
    #[validate(required)]
    pub description: String,
    pub feature_image: Option<String>,
    pub content_html: Option<String>,
    pub content_json: Option<serde_json::Value>,
}

#[laravel::input(fills = BlogPost)]
#[validate(authenticated)]
pub struct UpdateBlogPost {
    pub title: Sometimes<String>,
    pub subtitle: Sometimes<Option<String>>,
    pub description: Sometimes<String>,
    pub feature_image: Sometimes<Option<String>>,
    pub content_html: Sometimes<Option<String>>,
    pub content_json: Sometimes<Option<serde_json::Value>>,
}

#[laravel::query]
pub struct BlogPostFilters {
    pub title: Option<String>,
    pub sortby: Option<String>,
}

pub async fn index(Query(filters): Query<BlogPostFilters>) -> laravel::Result<Json<Paginator<BlogPost>>> {
    let mut query = BlogPost::query().with(BlogPost::tags);

    if let Some(ref title) = filters.title {
        query = query.filter(BlogPost::title.like(format!("%{title}%")));
    }

    if let Some(ref sortby) = filters.sortby {
        match sortby.as_str() {
            "title" => query = query.order_by(BlogPost::title),
            _ => query = query.order_by(BlogPost::created_at.desc()),
        }
    } else {
        query = query.order_by(BlogPost::created_at.desc());
    }

    let blog_posts = query.order_by(BlogPost::id.desc()).paginate(25).await?;

    Ok(Json(blog_posts))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreBlogPost>,
) -> laravel::Result<Json<BlogPost>> {
    let blog_post = create!(BlogPost { author: &user, ..input }).await?;

    Ok(Json(blog_post))
}

pub async fn show(mut blog_post: BlogPost) -> laravel::Result<Json<BlogPost>> {
    blog_post.load(BlogPost::tags).await?;

    Ok(Json(blog_post))
}

pub async fn update(mut blog_post: BlogPost, Valid(input): Valid<UpdateBlogPost>) -> laravel::Result<Json<BlogPost>> {
    update!(blog_post { ..input }).await?;

    blog_post.load(BlogPost::tags).await?;

    Ok(Json(blog_post))
}
