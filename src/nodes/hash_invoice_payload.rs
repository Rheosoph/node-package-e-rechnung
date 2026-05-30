use super::*;

static HASH_PAYLOAD_SPEC: NodeSpec = NodeSpec {
    name: "hash_invoice_payload",
    friendly_name: "Hash Invoice Payload",
    description: "Creates a deterministic non-cryptographic payload hash for local duplicate keys and audit references.",
    category: "E-Rechnung/Utilities",
    pins: HASH_PAYLOAD_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(HashInvoicePayloadNode, HASH_PAYLOAD_SPEC, run_hash_payload);
