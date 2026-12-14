use time::macros::format_description;
use time::Month;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use sqlx::PgPool;

use crate::{crud::blog::Blog, utils::html::HtmlTemplate};

use askama::Template;
use sqlx::types::time::Date;

#[derive(Template)]
#[template(path = "blog.html")]
struct BlogTemplate {
    id: i32,
    title: String,
    summary: String,
    body: String,
    date: Date,
    date_iso: String,
    keywords: String,
    tags_keywords: String,
    has_tags: bool,
}

pub async fn blog(State(pool): State<PgPool>, Path(id): Path<i32>) -> impl IntoResponse {
    match Blog::get_blog(&pool, id).await {
        Ok(blog) => {
            // Format date as ISO 8601 for structured data
            let date_format = format_description!("[year]-[month]-[day]");
            let date_iso = blog.date.format(&date_format).unwrap_or_default();

            // Create keywords string from tags
            let keywords = if blog.tags.is_empty() {
                "Daniel Steman, software engineering, tech blog".to_string()
            } else {
                format!(
                    "{}, Daniel Steman, software engineering, tech blog",
                    blog.tags.join(", ")
                )
            };

            // Create tags keywords for structured data
            let tags_keywords = blog.tags.join(", ");

            HtmlTemplate(BlogTemplate {
                id,
                title: blog.title.clone(),
                summary: blog.summary.clone(),
                body: blog.body.clone(),
                date: blog.date,
                date_iso,
                keywords,
                tags_keywords,
                has_tags: !blog.tags.is_empty(),
            })
            .into_response()
        }
        Err(_) => {
            let error_date = Date::from_calendar_date(1995, Month::April, 13).unwrap();
            let date_format = format_description!("[year]-[month]-[day]");
            let date_iso = error_date.format(&date_format).unwrap_or_default();

            let page = HtmlTemplate(BlogTemplate {
                id: 0,
                title: "Not Found".to_string(),
                summary: "Blog post not found".to_string(),
                body: "This blog hasn't been written yet...".to_string(),
                date: error_date,
                date_iso,
                keywords: "Daniel Steman, software engineering, tech blog".to_string(),
                tags_keywords: String::new(),
                has_tags: false,
            });
            (StatusCode::NOT_FOUND, page).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ld_survives_quotes_and_script_tags() {
        let title = r#"It's a "test" </script>"#;
        let html = BlogTemplate {
            id: 1,
            title: title.to_string(),
            summary: "Summary & more".to_string(),
            body: String::new(),
            date: Date::from_calendar_date(2026, Month::January, 1).unwrap(),
            date_iso: "2026-01-01".to_string(),
            keywords: String::new(),
            tags_keywords: "mcp, rust".to_string(),
            has_tags: true,
        }
        .render()
        .unwrap();

        let start = html.find(r#"<script type="application/ld+json">"#).unwrap();
        let rest = &html[start..];
        let json = &rest[rest.find('>').unwrap() + 1..rest.find("</script>").unwrap()];
        let data: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(data["headline"], title);
        assert_eq!(data["description"], "Summary & more");
        assert_eq!(data["keywords"], "mcp, rust");
    }
}
