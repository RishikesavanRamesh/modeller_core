use serde::{Serialize, Deserialize};
use async_trait::async_trait;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum EntityType { Map, Graph, Volume, Mission }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RegistryRecord {
    pub id: i64,
    pub entity_type: String,
    pub entity_id: String,
    pub version: i32,
    pub blob: Vec<u8>,
    pub parent_id: Option<i64>,
    pub map_ref_id: Option<i64>, // Link to the Map ID
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub struct NewRecord {
    pub entity_type: EntityType,
    pub entity_id: String,
    pub version: i32,
    pub blob: Vec<u8>,
    pub map_ref_id: Option<i64>, // Link to the Map ID
    pub parent_id: Option<i64>,
}
#[async_trait]
pub trait EntityRepository: Send + Sync {
    async fn save(&self, record: NewRecord) -> anyhow::Result<i64>;
    async fn list_all(&self) -> anyhow::Result<Vec<RegistryRecord>>;
  //  async fn get_latest_by_entity(&self, entity_id: &str) -> anyhow::Result<Option<RegistryRecord>>;
  //  async fn get_history(&self, entity_id: &str) -> anyhow::Result<Vec<RegistryRecord>>;
}

pub mod map;
pub mod graphs;
pub use map::{UnifiedMap, UnifiedSpatialHeader, Pose, GraphData};