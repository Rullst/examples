use rullst::Server;

#[rullst::runtime::main]
async fn main() -> Result<(), rullst_blog_example::AppError> {
    // `cargo run -- <artisan command>` runs Rullst's maintenance commands.
    rullst::artisan!(vec![]);

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://blog.db?mode=rwc".to_string());
    rullst::db::Orm::init(&database_url).await?;
    rullst_blog_example::db::prepare().await?;

    let router = rullst_blog_example::router()?;
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|port| port.parse().ok())
        .unwrap_or(3000);

    println!("Rullst Showcase on http://127.0.0.1:{port}");
    println!("  Nexus: http://127.0.0.1:{port}/nexus  Studio: http://127.0.0.1:{port}/studio");
    Server::new(router).run(port).await?;
    Ok(())
}
