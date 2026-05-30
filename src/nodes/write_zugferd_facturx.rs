use super::*;

static WRITE_ZUGFERD_FACTURX_SPEC: NodeSpec = NodeSpec {
    name: "write_zugferd_facturx",
    friendly_name: "Write ZUGFeRD/Factur-X",
    description: "Writes a hybrid ZUGFeRD/Factur-X PDF FlowPath with embedded structured XML.",
    category: "E-Rechnung/Write",
    pins: WRITE_ZUGFERD_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: true,
};

catalog_node!(
    WriteZugferdFacturxNode,
    WRITE_ZUGFERD_FACTURX_SPEC,
    run_pending_host_feature
);
