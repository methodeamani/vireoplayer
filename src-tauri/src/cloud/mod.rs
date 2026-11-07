use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CloudProvider { None, GoogleDrive, Dropbox, Onedrive };

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudStatus { provider: CloudProvider, connected: bool, last_error: Option<String>, };

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudFile { id: String, name: String, path: String, size: u64, };
