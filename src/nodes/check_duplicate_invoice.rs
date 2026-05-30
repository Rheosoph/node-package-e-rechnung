use super::*;

static CHECK_DUPLICATE_SPEC: NodeSpec = NodeSpec {
    name: "check_duplicate_invoice",
    friendly_name: "Check Duplicate Invoice",
    description:
        "Builds a deterministic duplicate key from seller, invoice number, date, and amount.",
    category: "E-Rechnung/Archive",
    pins: DUPLICATE_CHECK_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    CheckDuplicateInvoiceNode,
    CHECK_DUPLICATE_SPEC,
    run_check_duplicate
);
