use super::*;

static SIGN_HASH_MANIFEST_SPEC: NodeSpec = NodeSpec {
    name: "sign_hash_manifest",
    friendly_name: "Sign Hash Manifest",
    description: "Creates a hash manifest for a set of FlowPath files.",
    category: "E-Rechnung/Archive",
    pins: HASH_MANIFEST_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: false,
};

catalog_node!(
    SignHashManifestNode,
    SIGN_HASH_MANIFEST_SPEC,
    run_sign_hash_manifest
);
