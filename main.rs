use crate::tak_server::TAKServer;

mod cot;
mod tak_server;

fn main() -> Result<(), std::io::Error> {

    let mut my_tak_server: TAKServer = TAKServer::new();
    my_tak_server.start_tak_server();
    my_tak_server.start_tak_listener();

    Ok(())
}