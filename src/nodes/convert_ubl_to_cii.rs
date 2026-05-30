use super::*;

static CONVERT_UBL_TO_CII_SPEC: NodeSpec = NodeSpec {
    name: "convert_ubl_to_cii",
    friendly_name: "UBL To CII",
    description:
        "Converts a UBL invoice XML FlowPath to CII XML FlowPath through the normalized model.",
    category: "E-Rechnung/Transform",
    pins: CONVERT_FILE_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: true,
};

catalog_node!(
    ConvertUblToCiiNode,
    CONVERT_UBL_TO_CII_SPEC,
    run_pending_host_feature
);
