use serde::{Deserialize, Serialize};

use crate::empty;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ApacheBuilds<'a> {
    pub assigned_labels: Vec<empty::Object>,
    #[serde(borrow)]
    pub mode: &'a str,
    #[serde(borrow)]
    pub node_description: &'a str,
    #[serde(borrow)]
    pub node_name: &'a str,
    pub num_executors: u32,
    pub description: String,
    #[serde(borrow)]
    pub jobs: Vec<Job<'a>>,
    pub overall_load: empty::Object,
    #[serde(borrow)]
    pub primary_view: View<'a>,
    pub quieting_down: bool,
    pub slave_agent_port: u32,
    pub unlabeled_load: empty::Object,
    pub use_crumbs: bool,
    pub use_security: bool,
    #[serde(borrow)]
    pub views: Vec<View<'a>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job<'a> {
    pub name: &'a str,
    pub url: &'a str,
    pub color: &'a str,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View<'a> {
    pub name: &'a str,
    pub url: &'a str,
}
