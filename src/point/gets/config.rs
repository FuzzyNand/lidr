use crate::gnosis::serialize::Deserialize;
use crate::gnosis::hash::{HashDigest, HashMap};
use crate::gnosis::version::SemVer;



#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LidrDaemonConfig {
    pub passport: PassportConfig,
    pub engine: EngineConfig,
}



#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassportConfig {
    pub name: String,
    pub author: String,
    #[serde(rename = "bodyHash")]
    pub body_hash: HashDigest, 
    pub version_lidr: SemVer,
    pub version_compiler: SemVer,
    pub description: String,
    pub alias: Option<Vec<String>>,
}



#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineConfig {
    
    pub plugins: HashMap<String, PluginConfig>,
    pub listen: ListenConfig,
    pub performance: PerformanceConfig,
    pub logging: LoggingConfig,
}



#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginConfig {
    pub src: String,
    pub hash: HashDigest,
    #[serde(default)] 
    pub activates_on: Option<Vec<String>>,
    #[serde(default)]
    pub permissions: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct ListenConfig {
    pub protocol: String, 
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceConfig {
    pub worker_threads: u32,
    pub plugin_quota: PluginQuota,
    pub hash_algo: String,
    pub storage_algo: String,
    
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginQuota {
    pub max_nodes: u32,
    pub max_alloc_bytes: u64,
}

#[derive(Debug, Deserialize)]
pub struct LoggingConfig {
    pub level: String, 
    pub output: String,
}
