//! An on-demand index of served Markdown pages and directed document references. Folder
//! membership is the node's route, never an edge; repeated and section links share one edge.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct DocumentGraph {
    pub nodes: Vec<DocumentGraphNode>,
    pub edges: Vec<DocumentGraphEdge>,
    #[serde(default)]
    pub topics: Vec<DocumentTopic>,
    #[serde(default)]
    pub similar: Vec<DocumentSimilarity>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct DocumentGraphNode {
    pub path: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct DocumentGraphEdge {
    pub source: String,
    pub target: String,
}

/// A semantic grouping, distinct from a physical folder and from an authored reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct DocumentTopic {
    pub id: String,
    pub title: String,
    pub paths: Vec<String>,
}

/// A model's similarity score, never an authored link or a dependency.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct DocumentSimilarity {
    pub source: String,
    pub target: String,
    pub score: f64,
}
