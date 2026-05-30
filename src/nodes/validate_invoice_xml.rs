use super::*;

static VALIDATE_XML_SPEC: NodeSpec = NodeSpec {
    name: "validate_invoice_xml",
    friendly_name: "Validate XML",
    description: "Performs local XML sanity checks before profile-specific validation.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_XML_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(ValidateXmlNode, VALIDATE_XML_SPEC, run_validate_xml);
