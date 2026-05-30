use super::*;

static CREATE_AUDIT_BUNDLE_SPEC: NodeSpec = NodeSpec {
    name: "create_audit_bundle",
    friendly_name: "Create Audit Bundle",
    description: "Creates an audit bundle manifest with original file, normalized JSON, report, and hash references.",
    category: "E-Rechnung/Archive",
    pins: AUDIT_BUNDLE_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: false,
};

catalog_node!(
    CreateAuditBundleNode,
    CREATE_AUDIT_BUNDLE_SPEC,
    run_create_audit_bundle
);
