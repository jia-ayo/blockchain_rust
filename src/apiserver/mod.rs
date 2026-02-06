use actix_web::{web, App, HttpResponse, HttpServer};
use serde::Deserialize;

pub struct ApiServer {
    port: u16,
}

impl ApiServer {
    pub fn new(port: u16) -> Self {
        return ApiServer {
            port
        }
    }
    async fn get_index() -> HttpResponse {
        HttpResponse::Ok().body("hello world!")
    }
    pub async fn run(&self) {
        let ser = HttpServer::new (|| {
            App::new().route("/", web::get().to(self::get_index()))
        });
        println!("Server run on port: {}", self.port);
        server.bind(("0.0.0.0", self.port)).unwrap().run().await.expect("error running the server");
    }
}