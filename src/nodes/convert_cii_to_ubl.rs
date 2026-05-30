use super::*;

static CONVERT_CII_TO_UBL_SPEC: NodeSpec = NodeSpec {
    name: "convert_cii_to_ubl",
    friendly_name: "CII To UBL",
    description:
        "Converts a CII invoice XML FlowPath to UBL XML FlowPath through the normalized model.",
    category: "E-Rechnung/Transform",
    pins: CONVERT_FILE_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: true,
};

catalog_node!(
    ConvertCiiToUblNode,
    CONVERT_CII_TO_UBL_SPEC,
    run_pending_host_feature
);
