#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::empty;

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(deny_unknown_fields, rename_all = "camelCase")
)]
pub struct ApacheBuilds {
    pub assigned_labels: Vec<empty::Object>,
    pub mode: String,
    pub node_description: String,
    pub node_name: String,
    pub num_executors: u32,
    pub description: String,
    pub jobs: Vec<Job>,
    pub overall_load: empty::Object,
    pub primary_view: View,
    pub quieting_down: bool,
    pub slave_agent_port: u32,
    pub unlabeled_load: empty::Object,
    pub use_crumbs: bool,
    pub use_security: bool,
    pub views: Vec<View>,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Job {
    pub name: String,
    pub url: String,
    pub color: String,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct View {
    pub name: String,
    pub url: String,
}
