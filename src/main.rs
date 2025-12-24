use actix_web::{web, App, HttpServer, middleware};
// import dotenv to load environment variables from .env file
use dotenv::dotenv;
// import log crate for logging
use env_logger::Env;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables from .env file
    dotenv().ok();
    // Initialize the logger
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
   HttpServer::new(|| {
        App::new()
            .wrap(middleware::Logger::default())
            .route("/", web::get().to(|| async { "Hello, Welcome to URL shortner\n" }))
    })
    .bind(("0.0.0.0", 3000))?
    .run()
    .await
}