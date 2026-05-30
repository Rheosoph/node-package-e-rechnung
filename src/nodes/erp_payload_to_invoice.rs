use super::*;

static ERP_PAYLOAD_TO_INVOICE_SPEC: NodeSpec = NodeSpec {
    name: "erp_payload_to_invoice",
    friendly_name: "ERP Payload To Invoice",
    description: "Maps a typed ERP payload to the normalized invoice model.",
    category: "E-Rechnung/Mapping",
    pins: ERP_IMPORT_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ErpPayloadToInvoiceNode,
    ERP_PAYLOAD_TO_INVOICE_SPEC,
    run_erp_payload_to_invoice
);
