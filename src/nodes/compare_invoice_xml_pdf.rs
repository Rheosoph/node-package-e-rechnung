use super::*;

static COMPARE_XML_PDF_SPEC: NodeSpec = NodeSpec {
    name: "compare_invoice_xml_pdf",
    friendly_name: "Compare XML vs PDF",
    description: "Compares structured XML and rendered PDF file references for review workflows.",
    category: "E-Rechnung/Utilities",
    pins: COMPARE_XML_PDF_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    CompareInvoiceXmlPdfNode,
    COMPARE_XML_PDF_SPEC,
    run_compare_xml_pdf
);
