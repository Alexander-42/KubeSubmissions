use actix_web::{middleware::Logger, web, App, HttpServer, Responder};

async fn index(port: web::Data<u16>) -> impl Responder {
    format!("Server started at port {}", port.get_ref())
}

pub async fn server(host: String, port: u16) -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("debug"));
    HttpServer::new(move || {
        App::new()
            .wrap(Logger::new("%a %r -> %s in %Dms"))
            .data(port)
            .service(web::resource("/").route(web::get().to(index)))
    })
    .bind((host, port))?
    .run()
    .await
}