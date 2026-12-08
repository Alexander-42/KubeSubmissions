mod web_server;

#[actix_web::main]
async fn main() {
    dotenv::dotenv().ok();
    println!("The service is starting");

    let port: u16 = std::env::var("PORT")
    .ok()
    .and_then(|p: String| p.parse().ok())
    .unwrap_or(8080);
    
    let host: String = std::env::var("HOST")
    .ok()
    .unwrap_or("127.0.0.1".to_string());
    
    println!("with PORT={port}");

    let _ = web_server::server(host, port).await;
}
