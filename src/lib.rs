use serde::{Serialize, Deserialize};
use async_trait::async_trait;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityType { Map, Graph, Volume, Mission }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RegistryRecord {
    pub id: i64,
    pub name: String,
    pub entity_type: EntityType,
    pub version: i32,
    pub blob: Vec<u8>,
}

#[async_trait]
pub trait SiteRepository: Send + Sync {
    async fn save(&self, record: RegistryRecord) -> anyhow::Result<i64>;
    async fn list_all(&self) -> anyhow::Result<Vec<RegistryRecord>>;
}