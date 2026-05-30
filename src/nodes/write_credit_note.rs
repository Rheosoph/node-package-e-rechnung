use super::*;

static WRITE_CREDIT_NOTE_SPEC: NodeSpec = NodeSpec {
    name: "write_credit_note",
    friendly_name: "Write Credit Note",
    description: "Writes a normalized credit note document as structured XML.",
    category: "E-Rechnung/Write",
    pins: WRITE_INVOICE_FILE_PINS,
    permissions: PERM_STORAGE_WRITE,
    score_profile: ScoreProfile::StorageWrite,
    long_running: false,
};

catalog_node!(WriteCreditNoteNode, WRITE_CREDIT_NOTE_SPEC, run_write_ubl);
