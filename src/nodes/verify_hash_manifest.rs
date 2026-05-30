use super::*;

static VERIFY_HASH_MANIFEST_SPEC: NodeSpec = NodeSpec {
    name: "verify_hash_manifest",
    friendly_name: "Verify Hash Manifest",
    description: "Verifies a previously written hash manifest file.",
    category: "E-Rechnung/Archive",
    pins: VERIFY_HASH_MANIFEST_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    VerifyHashManifestNode,
    VERIFY_HASH_MANIFEST_SPEC,
    run_verify_hash_manifest
);
