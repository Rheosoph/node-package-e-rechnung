use super::*;

static EXTRACT_APPROVAL_FIELDS_SPEC: NodeSpec = NodeSpec {
    name: "extract_approval_fields",
    friendly_name: "Extract Approval Fields",
    description: "Extracts the fields commonly needed for invoice approval workflows.",
    category: "E-Rechnung/Review",
    pins: APPROVAL_FIELDS_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ExtractApprovalFieldsNode,
    EXTRACT_APPROVAL_FIELDS_SPEC,
    run_approval_fields
);
