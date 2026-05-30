use super::*;

static DETECT_FORMAT_SPEC: NodeSpec = NodeSpec {
    name: "detect_e_rechnung_format",
    friendly_name: "Detect E-Rechnung Format",
    description: "Detects XRechnung, ZUGFeRD/Factur-X, UBL, CII, Peppol, XML, and PDF containers from a FlowPath.",
    category: "E-Rechnung/Read",
    pins: DETECT_FORMAT_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    DetectInvoiceFormatNode,
    DETECT_FORMAT_SPEC,
    run_detect_format
);
