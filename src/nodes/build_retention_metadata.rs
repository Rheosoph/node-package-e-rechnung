use super::*;

static RETENTION_METADATA_SPEC: NodeSpec = NodeSpec {
    name: "build_retention_metadata",
    friendly_name: "Retention Metadata",
    description: "Builds retention metadata for invoice archiving workflows.",
    category: "E-Rechnung/Archive",
    pins: RETENTION_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    BuildRetentionMetadataNode,
    RETENTION_METADATA_SPEC,
    run_retention_metadata
);
