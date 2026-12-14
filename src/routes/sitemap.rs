use axum::{extract::State, http::header, response::IntoResponse};
use sqlx::PgPool;

use crate::crud::blog::Blog;

const BASE_URL: &str = "https://www.danielsteman.com";
const STATIC_PATHS: [&str; 4] = ["/", "/blogs", "/about", "/radar"];

pub async fn sitemap_xml(State(pool): State<PgPool>) -> impl IntoResponse {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in STATIC_PATHS {
        xml.push_str(&format!("  <url><loc>{BASE_URL}{path}</loc></url>\n"));
    }
    let entries = Blog::get_sitemap_entries(&pool).await.unwrap_or_else(|err| {
        eprintln!("Error fetching sitemap entries: {}", err);
        vec![]
    });
    for (id, date) in entries {
        xml.push_str(&format!(
            "  <url><loc>{BASE_URL}/blog/{id}</loc><lastmod>{date}</lastmod></url>\n"
        ));
    }
    xml.push_str("</urlset>\n");
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], xml)
}
