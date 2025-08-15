use std::str::FromStr;
use std::sync::{Arc, RwLock};
use trust_dns_server::authority::ZoneType;
use trust_dns_server::proto::rr::{Name, RData, Record};
use trust_dns_server::store::in_memory::InMemoryAuthority;

/// Creates a DNS zone with a default A record for example.com
pub async fn create_dns_zone() -> Arc<RwLock<InMemoryAuthority>> {
    let origin = Name::from_str("example.com.").unwrap();
    let mut authority = InMemoryAuthority::empty(origin.clone(), ZoneType::Primary, false);
    let record = Record::from_rdata(
        Name::from_str("example.com.").unwrap(),
        3600,
        RData::A([127, 0, 0, 1].into()),
    );
    authority.upsert(record, 0);
    Arc::new(RwLock::new(authority))
}

/// Creates a DNS zone with custom origin and IP
pub async fn create_custom_dns_zone(origin_name: &str, ip_octets: [u8; 4]) -> Result<Arc<RwLock<InMemoryAuthority>>, Box<dyn std::error::Error>> {
    let origin = Name::from_str(origin_name)?;
    let mut authority = InMemoryAuthority::empty(origin.clone(), ZoneType::Primary, false);
    let record = Record::from_rdata(
        origin.clone(),
        3600,
        RData::A(ip_octets.into()),
    );
    authority.upsert(record, 0);
    Ok(Arc::new(RwLock::new(authority)))
}
