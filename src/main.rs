use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::{Arc, RwLock};
use tokio::net::UdpSocket;
use trust_dns_server::ServerFuture;
use trust_dns_server::authority::{Catalog, ZoneType};
use trust_dns_server::proto::rr::{Name, RData, Record};
use trust_dns_server::store::in_memory::InMemoryAuthority;

async fn create_dns_zone() -> Arc<RwLock<InMemoryAuthority>> {
    let origin = Name::from_str("example.com").unwrap();
    let mut authority = InMemoryAuthority::empty(origin.clone(), ZoneType::Primary, false);
    let record = Record::from_rdata(
        Name::from_str("example.com").unwrap(),
        3600,
        RData::A([127, 0, 0, 1].into()),
    );
    authority.upsert(record, 0);
    Arc::new(RwLock::new(authority))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "127.0.0.1:3000".parse::<SocketAddr>().unwrap();
    let mut catalog = Catalog::new();
    let authority = create_dns_zone().await;
    catalog.upsert(
        Name::from_str("example.com.").unwrap().into(),
        Box::new(authority),
    );
    let mut server_future = ServerFuture::new(catalog);
    let socket = UdpSocket::bind(&addr).await?;
    server_future.register_socket(socket);
    println!("DNS server running on {}", addr);
    server_future.block_until_done().await?;
    Ok(())
}
