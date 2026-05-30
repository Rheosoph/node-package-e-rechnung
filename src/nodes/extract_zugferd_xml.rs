use super::*;

static EXTRACT_ZUGFERD_XML_SPEC: NodeSpec = NodeSpec {
    name: "extract_zugferd_xml",
    friendly_name: "Extract ZUGFeRD XML",
    description:
        "Extracts the structured XML payload from a ZUGFeRD/Factur-X PDF into a FlowPath XML file.",
    category: "E-Rechnung/Read",
    pins: EXTRACT_ZUGFERD_XML_PINS,
    permissions: PERM_STORAGE_READ_WRITE,
    score_profile: ScoreProfile::StorageReadWrite,
    long_running: true,
};

catalog_node!(
    ExtractZugferdXmlNode,
    EXTRACT_ZUGFERD_XML_SPEC,
    run_pending_host_feature
);
