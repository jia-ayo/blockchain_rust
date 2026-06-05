pub mod apiserver;
pub mod blockchain;
pub mod wallet;
use crate::apiserver::ApiServer;
use actix_web::middleware::Logger;
use std::thread;
use tokio::runtime::Runtime;

#[actix_web::main]
async fn main() {
    env_logger::init();
    // let server = ApiServer::new(5000);
    // server.get_neighbours()

    let ports = vec![5000, 5001, 5002];
    let mut handles = vec![];
    for port in ports {
        let server = ApiServer::new(port);
        let handle = thread::spawn(move || {
            let runtime = Runtime::new().unwrap();
            runtime.block_on(server.run());
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap()
    }
}
