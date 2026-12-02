use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatStatus {
    Supported,
    AiAssisted,
    ManualReview,
    Unsupported,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FeatureRule {
    pub status: CompatStatus,
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PackageRule {
    pub status: CompatStatus,
    pub rust_target: String,
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CompatibilityProfile {
    pub source_laravel_version: String,
    pub target_rust_framework: String,
    pub notes: String,
    pub features: BTreeMap<String, FeatureRule>,
    pub packages: BTreeMap<String, PackageRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhpClassInfo {
    pub name: String,
    pub path: String,
    pub namespace: Option<String>,
    pub extends: Option<String>,
    pub traits: Vec<String>,
    pub imports: Vec<String>,
    pub methods: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteEntry {
    pub slice: String,
    pub priority: u8,
    pub method: String,
    pub uri: String,
    pub handler: String,
    pub source_file: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageCompatibility {
    pub package: String,
    pub constraint: String,
    pub status: CompatStatus,
    pub rust_target: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub relation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyGraph {
    pub nodes: Vec<String>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnalysisSummary {
    pub supported_features: usize,
    pub ai_assisted_features: usize,
    pub manual_review: usize,
    pub unsupported_packages: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectAnalysis {
    pub project_dir: String,
    pub detected_laravel_version: String,
    pub profile_used: String,
    pub routes: Vec<RouteEntry>,
    pub models: Vec<PhpClassInfo>,
    pub controllers: Vec<PhpClassInfo>,
    pub form_requests: Vec<PhpClassInfo>,
    pub services: Vec<PhpClassInfo>,
    pub middleware: Vec<PhpClassInfo>,
    pub policies: Vec<PhpClassInfo>,
    pub jobs: Vec<PhpClassInfo>,
    pub events: Vec<PhpClassInfo>,
    pub migrations: Vec<String>,
    pub packages: Vec<PackageCompatibility>,
    pub graph: DependencyGraph,
    pub summary: AnalysisSummary,
}
