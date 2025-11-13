mod models;
mod password;
mod analysis;
mod handlers;
mod html;
mod hibp;
mod bruteforce;

use actix_web::{App, HttpServer, web};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("\n🔐 Password Security Suite v1.0.0");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("🚀 Server starting...");
    println!("📡 Listening on http://127.0.0.1:8080");
    println!("📖 Open your browser and visit the URL above");
    println!("⚡ Press Ctrl+C to stop the server\n");
    
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(handlers::index))
            .route("/api/generate", web::post().to(handlers::generate))
            .route("/api/analyze", web::post().to(handlers::analyze))
            .route("/api/check-pwned", web::post().to(handlers::check_pwned))
            .route("/api/brute-force", web::post().to(handlers::brute_force))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

