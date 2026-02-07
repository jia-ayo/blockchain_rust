use crate::blockchain::BlockChain;
use crate::wallet::Wallet;
use actix_web::{web, App, HttpResponse, HttpServer};
use log::{debug, error, info, trace, warn};
use serde::Deserialize;
use std::sync::Arc;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ApiServer {
    port: u16,
    cache: HashMap<String, BlockChain>, 
}

impl ApiServer {
    pub fn new(port: u16) -> Self {
        let mut api_server =  ApiServer { 
            port,
            cache: HashMap::new()
        };
        let wallet_miner = Wallet::new();
        api_server.cache.insert(
            "blockchain".to_string(),
            BlockChain::new(wallet_miner.get_address())
        );
        return api_server;

    }
    async fn get_index(&self) -> HttpResponse {
       let blockchain = self.cache.get("blockchain").unwrap();
       let first_block = blockchain[0].clone();
       let block_json = serde_json::to_string(&first_block).unwrap();
       debug!("block json: {:?}", block_json);
       HttpResponse::Ok().json(block_json)
    }
    pub async fn get_index_handler(data: web::Data<Arc<ApiServer>>) -> HttpResponse {
        info!("Recieving request at '/' endpoint");
        debug!("Handler recieved ApiServer data: {:?}", data);

        data.get_ref().get_index().await
    }

    pub async fn run(&self) {
        /*
        the server will create 4 worker threads to handle requests,
        share data,
        use Arc automatic resource counter to wrap the api server
         */
        let api = Arc::new(self.clone());

        let server= HttpServer::new(
            move || {
                App::new()
                .app_data(web::Data::new(api.clone()))
                .wrap(actix_web::middleware::Logger::default())
                .route("/", web::get().to(Self::get_index_handler))

            }
        );
        println!("Server running on port: {}", self.port);
         server
            .bind(("0.0.0.0", self.port))
            .unwrap()
            .run()
            .await
            .expect("error running the server");
        
        // let server = HttpServer::new(|| App::new().route("/", web::get().to(Self::get_index)));
       
    }
}
