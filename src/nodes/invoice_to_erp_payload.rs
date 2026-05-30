use super::*;

static INVOICE_TO_ERP_PAYLOAD_SPEC: NodeSpec = NodeSpec {
    name: "invoice_to_erp_payload",
    friendly_name: "Invoice To ERP Payload",
    description: "Maps a normalized invoice to a typed ERP payload.",
    category: "E-Rechnung/Mapping",
    pins: ERP_EXPORT_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    InvoiceToErpPayloadNode,
    INVOICE_TO_ERP_PAYLOAD_SPEC,
    run_invoice_to_erp_payload
);
