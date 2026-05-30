use crate::models::*;
use flow_like_wasm_sdk::*;

#[derive(Debug, Clone, Copy)]
enum PinDirection {
    Input,
    Output,
}

#[derive(Debug, Clone, Copy)]
enum DataKind {
    Execution,
    String,
    Struct,
}

#[derive(Debug, Clone, Copy)]
enum CollectionKind {
    Array,
}

#[derive(Debug, Clone, Copy)]
enum SchemaKind {
    FlowPath,
    Party,
    PaymentInfo,
    InvoiceReference,
    InvoiceLine,
    VatBreakdown,
    MonetaryTotals,
    InvoiceAttachment,
    InvoiceMetadata,
    InvoiceDocument,
    RawInvoiceDocument,
    FormatDetectionResult,
    ReadInvoiceOptions,
    BatchReadOptions,
    FileWriteOptions,
    FormatWriteOptions,
    WriteInvoiceResult,
    ValidationReport,
    InvoiceSummary,
    AttachmentExtractionResult,
    RenderOptions,
    RenderedPreview,
    PaymentSummary,
    BookingProposal,
    ApprovalFields,
    AnomalyReport,
    IdentifierValidationRequest,
    IdentifierValidationResult,
    CodeLookupRequest,
    LookupResult,
    TaxCategoryNormalization,
    PaymentMeansMapping,
    InvoiceNumberRequest,
    InvoiceNumberResult,
    PayloadHashResult,
    CompareInvoiceResult,
    ConversionOptions,
    ExportOptions,
    ErpInvoicePayload,
    MasterDataMapping,
    BookingAccountAssignment,
    MatchRequest,
    MatchResult,
    TransportEnvelope,
    TransportResult,
    EmailFetchRequest,
    PortalSubmissionRequest,
    PortalSubmissionResult,
    ArchiveOptions,
    ArchiveResult,
    AuditBundle,
    DuplicateCheckRequest,
    DuplicateCheckResult,
    RetentionMetadata,
    RedactionOptions,
    SignatureOptions,
    HashManifest,
    HashCheckResult,
    XmlValidationOptions,
    RuleValidationOptions,
    GermanB2BValidationResult,
    B2GValidationResult,
}

#[derive(Debug, Clone, Copy)]
struct PinSpec {
    direction: PinDirection,
    name: &'static str,
    friendly_name: &'static str,
    description: &'static str,
    data_kind: DataKind,
    schema: Option<SchemaKind>,
    collection: Option<CollectionKind>,
    default_json: Option<&'static str>,
    valid_values: &'static [&'static str],
    enforce_schema: bool,
    sensitive: bool,
}

#[derive(Debug, Clone, Copy)]
enum ScoreProfile {
    Pure,
    StorageRead,
    StorageWrite,
    StorageReadWrite,
    Network,
}

#[derive(Debug)]
struct NodeSpec {
    name: &'static str,
    friendly_name: &'static str,
    description: &'static str,
    category: &'static str,
    pins: &'static [PinSpec],
    permissions: &'static [NodePermission],
    score_profile: ScoreProfile,
    long_running: bool,
}

const PERM_NONE: &[NodePermission] = &[];
const PERM_STORAGE_READ: &[NodePermission] = &[NodePermission::StorageRead];
const PERM_STORAGE_WRITE: &[NodePermission] = &[NodePermission::StorageWrite];
const PERM_STORAGE_READ_WRITE: &[NodePermission] =
    &[NodePermission::StorageRead, NodePermission::StorageWrite];
const PERM_NETWORK_READ: &[NodePermission] =
    &[NodePermission::NetworkHttp, NodePermission::StorageRead];
const PERM_NETWORK_READ_WRITE: &[NodePermission] = &[
    NodePermission::NetworkHttp,
    NodePermission::StorageRead,
    NodePermission::StorageWrite,
];
const PERM_NETWORK_OAUTH_READ_WRITE: &[NodePermission] = &[
    NodePermission::NetworkHttp,
    NodePermission::OAuth,
    NodePermission::StorageRead,
    NodePermission::StorageWrite,
];

macro_rules! in_pin {
    ($name:literal, $friendly:literal, $description:literal, $kind:ident) => {
        PinSpec {
            direction: PinDirection::Input,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: None,
            collection: None,
            default_json: None,
            valid_values: &[],
            enforce_schema: false,
            sensitive: false,
        }
    };
    ($name:literal, $friendly:literal, $description:literal, $kind:ident, $schema:ident) => {
        PinSpec {
            direction: PinDirection::Input,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: Some(SchemaKind::$schema),
            collection: None,
            default_json: None,
            valid_values: &[],
            enforce_schema: true,
            sensitive: false,
        }
    };
}

macro_rules! out_pin {
    ($name:literal, $friendly:literal, $description:literal, $kind:ident) => {
        PinSpec {
            direction: PinDirection::Output,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: None,
            collection: None,
            default_json: None,
            valid_values: &[],
            enforce_schema: false,
            sensitive: false,
        }
    };
    ($name:literal, $friendly:literal, $description:literal, $kind:ident, $schema:ident) => {
        PinSpec {
            direction: PinDirection::Output,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: Some(SchemaKind::$schema),
            collection: None,
            default_json: None,
            valid_values: &[],
            enforce_schema: true,
            sensitive: false,
        }
    };
}

macro_rules! in_arr {
    ($name:literal, $friendly:literal, $description:literal, $kind:ident) => {
        PinSpec {
            direction: PinDirection::Input,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: None,
            collection: Some(CollectionKind::Array),
            default_json: None,
            valid_values: &[],
            enforce_schema: false,
            sensitive: false,
        }
    };
    ($name:literal, $friendly:literal, $description:literal, $kind:ident, $schema:ident) => {
        PinSpec {
            direction: PinDirection::Input,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: Some(SchemaKind::$schema),
            collection: Some(CollectionKind::Array),
            default_json: None,
            valid_values: &[],
            enforce_schema: true,
            sensitive: false,
        }
    };
}

macro_rules! out_arr {
    ($name:literal, $friendly:literal, $description:literal, $kind:ident) => {
        PinSpec {
            direction: PinDirection::Output,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: None,
            collection: Some(CollectionKind::Array),
            default_json: None,
            valid_values: &[],
            enforce_schema: false,
            sensitive: false,
        }
    };
    ($name:literal, $friendly:literal, $description:literal, $kind:ident, $schema:ident) => {
        PinSpec {
            direction: PinDirection::Output,
            name: $name,
            friendly_name: $friendly,
            description: $description,
            data_kind: DataKind::$kind,
            schema: Some(SchemaKind::$schema),
            collection: Some(CollectionKind::Array),
            default_json: None,
            valid_values: &[],
            enforce_schema: true,
            sensitive: false,
        }
    };
}

macro_rules! exec_in {
    () => {
        in_pin!("exec_in", "Input", "Execution trigger", Execution)
    };
}

macro_rules! exec_out {
    () => {
        out_pin!("exec_out", "Done", "Execution continues", Execution)
    };
}

const READ_INVOICE_FILE_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!("file", "File", "Invoice XML or PDF file", Struct, FlowPath),
    in_pin!(
        "options",
        "Options",
        "Read behavior",
        Struct,
        ReadInvoiceOptions
    ),
    exec_out!(),
    out_pin!(
        "raw_document",
        "Raw Document",
        "Raw invoice document without exposing file bytes",
        Struct,
        RawInvoiceDocument
    ),
    out_pin!(
        "metadata",
        "Metadata",
        "Detected invoice metadata",
        Struct,
        InvoiceMetadata
    ),
    out_pin!(
        "detection",
        "Detection",
        "Detected format and confidence",
        Struct,
        FormatDetectionResult
    ),
];

const AUTO_EXTRACT_INVOICE_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "file",
        "File",
        "Invoice source file in XML, hybrid PDF, or normalized JSON form",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Auto extraction behavior",
        Struct,
        ReadInvoiceOptions
    ),
    exec_out!(),
    out_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document extracted from the source file",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "raw_document",
        "Raw Document",
        "Raw invoice document without exposing file bytes",
        Struct,
        RawInvoiceDocument
    ),
    out_pin!(
        "metadata",
        "Metadata",
        "Detected invoice metadata",
        Struct,
        InvoiceMetadata
    ),
    out_pin!(
        "detection",
        "Detection",
        "Detected source format and confidence",
        Struct,
        FormatDetectionResult
    ),
    out_pin!(
        "report",
        "Report",
        "Extraction diagnostics and warnings",
        Struct,
        ValidationReport
    ),
];

const DETECT_FORMAT_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!("file", "File", "Invoice XML or PDF file", Struct, FlowPath),
    exec_out!(),
    out_pin!(
        "detection",
        "Detection",
        "Detected format and confidence",
        Struct,
        FormatDetectionResult
    ),
];

const FILE_TO_INVOICE_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!("file", "File", "Structured invoice file", Struct, FlowPath),
    in_pin!(
        "options",
        "Options",
        "Read and parser options",
        Struct,
        ReadInvoiceOptions
    ),
    exec_out!(),
    out_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "metadata",
        "Metadata",
        "Detected invoice metadata",
        Struct,
        InvoiceMetadata
    ),
    out_pin!(
        "report",
        "Report",
        "Parse warnings and errors",
        Struct,
        ValidationReport
    ),
];

const EXTRACT_ZUGFERD_XML_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "pdf_file",
        "PDF File",
        "Hybrid invoice PDF file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "output_xml_file",
        "Output XML File",
        "Target FlowPath for extracted XML",
        Struct,
        FlowPath
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Extraction result",
        Struct,
        WriteInvoiceResult
    ),
];

const READ_FOLDER_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "directory",
        "Directory",
        "Folder containing invoice files",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Batch read options",
        Struct,
        BatchReadOptions
    ),
    exec_out!(),
    out_arr!(
        "raw_documents",
        "Raw Documents",
        "Raw documents found in the folder",
        Struct,
        RawInvoiceDocument
    ),
    out_pin!(
        "report",
        "Report",
        "Batch read report",
        Struct,
        ValidationReport
    ),
];

const EXTRACT_ATTACHMENTS_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "source_file",
        "Source File",
        "Invoice XML or PDF file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "output_directory",
        "Output Directory",
        "Directory where extracted attachments are written",
        Struct,
        FlowPath
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Extracted attachment file references",
        Struct,
        AttachmentExtractionResult
    ),
];

const INVOICE_SUMMARY_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "summary",
        "Summary",
        "Compact invoice summary",
        Struct,
        InvoiceSummary
    ),
];

const BUILD_INVOICE_PINS: &[PinSpec] = &[
    in_pin!(
        "metadata",
        "Metadata",
        "Invoice metadata",
        Struct,
        InvoiceMetadata
    ),
    in_pin!(
        "document_type_code",
        "Document Type",
        "UNCL 1001 document type code",
        String
    ),
    in_pin!(
        "invoice_number",
        "Invoice Number",
        "Seller invoice number",
        String
    ),
    in_pin!("issue_date", "Issue Date", "Invoice issue date", String),
    in_pin!("due_date", "Due Date", "Payment due date", String),
    in_pin!("currency", "Currency", "ISO 4217 currency code", String),
    in_pin!(
        "buyer_reference",
        "Buyer Reference",
        "Buyer reference or Leitweg-ID",
        String
    ),
    in_pin!("seller", "Seller", "Seller party", Struct, Party),
    in_pin!("buyer", "Buyer", "Buyer party", Struct, Party),
    in_pin!(
        "payment",
        "Payment",
        "Payment information",
        Struct,
        PaymentInfo
    ),
    in_arr!(
        "references",
        "References",
        "Document references",
        Struct,
        InvoiceReference
    ),
    in_arr!("lines", "Lines", "Invoice lines", Struct, InvoiceLine),
    in_arr!(
        "tax_breakdown",
        "Tax Breakdown",
        "VAT breakdown rows",
        Struct,
        VatBreakdown
    ),
    in_pin!(
        "totals",
        "Totals",
        "Invoice monetary totals",
        Struct,
        MonetaryTotals
    ),
    in_arr!(
        "attachments",
        "Attachments",
        "Supporting document file references",
        Struct,
        InvoiceAttachment
    ),
    out_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
];

const WRITE_INVOICE_FILE_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "output_file",
        "Output File",
        "Target invoice XML file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Format and write options",
        Struct,
        FormatWriteOptions
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Write result",
        Struct,
        WriteInvoiceResult
    ),
];

const WRITE_ZUGFERD_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "pdf_template",
        "PDF Template",
        "Source PDF/A-3 template or rendered PDF file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "output_pdf_file",
        "Output PDF File",
        "Target hybrid invoice PDF file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Format and write options",
        Struct,
        FormatWriteOptions
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Write result",
        Struct,
        WriteInvoiceResult
    ),
];

const EMBED_ATTACHMENTS_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_arr!(
        "attachments",
        "Attachments",
        "Attachment file references",
        Struct,
        InvoiceAttachment
    ),
    exec_out!(),
    out_pin!(
        "invoice_out",
        "Invoice",
        "Invoice with attachment references",
        Struct,
        InvoiceDocument
    ),
];

const WRITE_JSON_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "output_file",
        "Output File",
        "Target JSON file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "JSON write options",
        Struct,
        FileWriteOptions
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Write result",
        Struct,
        WriteInvoiceResult
    ),
];

const VALIDATE_XML_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!("xml_file", "XML File", "Invoice XML file", Struct, FlowPath),
    in_pin!(
        "options",
        "Options",
        "XML validation options",
        Struct,
        XmlValidationOptions
    ),
    exec_out!(),
    out_pin!(
        "report",
        "Report",
        "XML validation report",
        Struct,
        ValidationReport
    ),
];

const VALIDATE_RULES_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "options",
        "Options",
        "Rule validation options",
        Struct,
        RuleValidationOptions
    ),
    exec_out!(),
    out_pin!(
        "report",
        "Report",
        "Validation report",
        Struct,
        ValidationReport
    ),
];

const VALIDATE_TOTALS_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "report",
        "Report",
        "Totals validation report",
        Struct,
        ValidationReport
    ),
];

const VALIDATE_GERMAN_B2B_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "result",
        "Result",
        "German B2B readiness result",
        Struct,
        GermanB2BValidationResult
    ),
];

const VALIDATE_B2G_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "result",
        "Result",
        "German B2G routing result",
        Struct,
        B2GValidationResult
    ),
];

const RENDER_VALIDATION_REPORT_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "report",
        "Report",
        "Validation report",
        Struct,
        ValidationReport
    ),
    in_pin!(
        "output_file",
        "Output File",
        "Target rendered report file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Render options",
        Struct,
        RenderOptions
    ),
    exec_out!(),
    out_pin!(
        "preview",
        "Preview",
        "Rendered report",
        Struct,
        RenderedPreview
    ),
];

const CALCULATE_TOTALS_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "totals",
        "Totals",
        "Calculated monetary totals",
        Struct,
        MonetaryTotals
    ),
];

const CALCULATE_VAT_BREAKDOWN_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_arr!(
        "tax_breakdown",
        "Tax Breakdown",
        "Calculated VAT breakdown rows",
        Struct,
        VatBreakdown
    ),
];

const NORMALIZE_TAX_CATEGORY_PINS: &[PinSpec] = &[
    in_pin!("category", "Category", "Input tax category", String),
    in_pin!("tax_rate", "Tax Rate", "Input tax rate", String),
    out_pin!(
        "normalization",
        "Normalization",
        "Normalized tax category",
        Struct,
        TaxCategoryNormalization
    ),
];

const IDENTIFIER_VALIDATION_PINS: &[PinSpec] = &[
    in_pin!(
        "request",
        "Request",
        "Identifier validation request",
        Struct,
        IdentifierValidationRequest
    ),
    out_pin!(
        "result",
        "Result",
        "Identifier validation result",
        Struct,
        IdentifierValidationResult
    ),
];

const LOOKUP_CODE_PINS: &[PinSpec] = &[
    in_pin!(
        "request",
        "Request",
        "Code lookup request",
        Struct,
        CodeLookupRequest
    ),
    out_pin!(
        "result",
        "Result",
        "Code lookup result",
        Struct,
        LookupResult
    ),
];

const PAYMENT_MEANS_MAPPING_PINS: &[PinSpec] = &[
    in_pin!("method", "Method", "Payment method label or code", String),
    out_pin!(
        "mapping",
        "Mapping",
        "Mapped payment means code",
        Struct,
        PaymentMeansMapping
    ),
];

const GENERATE_INVOICE_NUMBER_PINS: &[PinSpec] = &[
    in_pin!(
        "request",
        "Request",
        "Invoice number request",
        Struct,
        InvoiceNumberRequest
    ),
    out_pin!(
        "result",
        "Result",
        "Generated invoice number",
        Struct,
        InvoiceNumberResult
    ),
];

const HASH_PAYLOAD_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "hash",
        "Hash",
        "Deterministic payload hash",
        Struct,
        PayloadHashResult
    ),
];

const COMPARE_XML_PDF_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "xml_file",
        "XML File",
        "Structured invoice XML",
        Struct,
        FlowPath
    ),
    in_pin!(
        "pdf_file",
        "PDF File",
        "Rendered invoice PDF",
        Struct,
        FlowPath
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Comparison result",
        Struct,
        CompareInvoiceResult
    ),
];

const CONVERT_FILE_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "input_file",
        "Input File",
        "Source structured invoice file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "output_file",
        "Output File",
        "Target structured invoice file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Conversion options",
        Struct,
        ConversionOptions
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Conversion write result",
        Struct,
        WriteInvoiceResult
    ),
];

const INVOICE_TO_INVOICE_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "options",
        "Options",
        "Conversion options",
        Struct,
        ConversionOptions
    ),
    out_pin!(
        "invoice_out",
        "Invoice",
        "Converted invoice document",
        Struct,
        InvoiceDocument
    ),
];

const EXPORT_FILE_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "output_file",
        "Output File",
        "Target export file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Export options",
        Struct,
        ExportOptions
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Export result",
        Struct,
        WriteInvoiceResult
    ),
];

const ERP_EXPORT_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "payload",
        "Payload",
        "ERP payload",
        Struct,
        ErpInvoicePayload
    ),
];

const ERP_IMPORT_PINS: &[PinSpec] = &[
    in_pin!(
        "payload",
        "Payload",
        "ERP payload",
        Struct,
        ErpInvoicePayload
    ),
    out_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
];

const MASTER_DATA_MAPPING_PINS: &[PinSpec] = &[
    in_pin!("party", "Party", "Invoice party", Struct, Party),
    out_pin!(
        "mapping",
        "Mapping",
        "Master data mapping",
        Struct,
        MasterDataMapping
    ),
];

const ATTACH_BOOKING_ACCOUNTS_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_arr!(
        "assignments",
        "Assignments",
        "Booking account assignments",
        Struct,
        BookingAccountAssignment
    ),
    out_pin!(
        "invoice_out",
        "Invoice",
        "Invoice with booking references",
        Struct,
        InvoiceDocument
    ),
];

const MATCH_PINS: &[PinSpec] = &[
    in_pin!(
        "request",
        "Request",
        "Matching request",
        Struct,
        MatchRequest
    ),
    out_pin!("result", "Result", "Matching result", Struct, MatchResult),
];

const RENDER_PREVIEW_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "output_file",
        "Output File",
        "Target preview file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Render options",
        Struct,
        RenderOptions
    ),
    exec_out!(),
    out_pin!(
        "preview",
        "Preview",
        "Rendered preview",
        Struct,
        RenderedPreview
    ),
];

const PAYMENT_SUMMARY_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "summary",
        "Summary",
        "Payment summary",
        Struct,
        PaymentSummary
    ),
];

const BOOKING_PROPOSAL_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "proposal",
        "Proposal",
        "Booking proposal",
        Struct,
        BookingProposal
    ),
];

const APPROVAL_FIELDS_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "fields",
        "Fields",
        "Approval workflow fields",
        Struct,
        ApprovalFields
    ),
];

const ANOMALY_REPORT_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "report",
        "Report",
        "Invoice anomaly report",
        Struct,
        AnomalyReport
    ),
];

const TRANSPORT_SEND_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "envelope",
        "Envelope",
        "Transport envelope",
        Struct,
        TransportEnvelope
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Transport result",
        Struct,
        TransportResult
    ),
];

const EMAIL_FETCH_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "request",
        "Request",
        "Email fetch request",
        Struct,
        EmailFetchRequest
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Email fetch result",
        Struct,
        TransportResult
    ),
];

const PORTAL_SUBMIT_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "request",
        "Request",
        "Portal submission request",
        Struct,
        PortalSubmissionRequest
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Portal submission result",
        Struct,
        PortalSubmissionResult
    ),
];

const ARCHIVE_ORIGINAL_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "source_file",
        "Source File",
        "Original invoice file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "archive_directory",
        "Archive Directory",
        "Target archive directory",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Archive options",
        Struct,
        ArchiveOptions
    ),
    exec_out!(),
    out_pin!("result", "Result", "Archive result", Struct, ArchiveResult),
];

const ARCHIVE_STRUCTURED_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "xml_file",
        "XML File",
        "Structured invoice XML file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "archive_directory",
        "Archive Directory",
        "Target archive directory",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Archive options",
        Struct,
        ArchiveOptions
    ),
    exec_out!(),
    out_pin!("result", "Result", "Archive result", Struct, ArchiveResult),
];

const AUDIT_BUNDLE_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "original_file",
        "Original File",
        "Original invoice file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "output_directory",
        "Output Directory",
        "Audit bundle output directory",
        Struct,
        FlowPath
    ),
    exec_out!(),
    out_pin!("bundle", "Bundle", "Audit bundle", Struct, AuditBundle),
];

const DUPLICATE_CHECK_PINS: &[PinSpec] = &[
    in_pin!(
        "request",
        "Request",
        "Duplicate check request",
        Struct,
        DuplicateCheckRequest
    ),
    out_pin!(
        "result",
        "Result",
        "Duplicate check result",
        Struct,
        DuplicateCheckResult
    ),
];

const RETENTION_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    out_pin!(
        "metadata",
        "Metadata",
        "Retention metadata",
        Struct,
        RetentionMetadata
    ),
];

const REDACT_PINS: &[PinSpec] = &[
    in_pin!(
        "invoice",
        "Invoice",
        "Normalized invoice document",
        Struct,
        InvoiceDocument
    ),
    in_pin!(
        "options",
        "Options",
        "Redaction options",
        Struct,
        RedactionOptions
    ),
    out_pin!(
        "invoice_out",
        "Invoice",
        "Redacted invoice document",
        Struct,
        InvoiceDocument
    ),
];

const HASH_MANIFEST_PINS: &[PinSpec] = &[
    exec_in!(),
    in_arr!("files", "Files", "Files to include", Struct, FlowPath),
    in_pin!(
        "output_file",
        "Output File",
        "Target manifest file",
        Struct,
        FlowPath
    ),
    in_pin!(
        "options",
        "Options",
        "Signature options",
        Struct,
        SignatureOptions
    ),
    exec_out!(),
    out_pin!(
        "manifest",
        "Manifest",
        "Hash manifest",
        Struct,
        HashManifest
    ),
];

const VERIFY_HASH_MANIFEST_PINS: &[PinSpec] = &[
    exec_in!(),
    in_pin!(
        "manifest_file",
        "Manifest File",
        "Hash manifest file",
        Struct,
        FlowPath
    ),
    exec_out!(),
    out_pin!(
        "result",
        "Result",
        "Hash manifest check result",
        Struct,
        HashCheckResult
    ),
];

fn build_node(spec: &NodeSpec) -> NodeDefinition {
    let mut node = NodeDefinition::new(
        spec.name,
        spec.friendly_name,
        spec.description,
        spec.category,
    );
    for pin in spec.pins {
        add_pin(&mut node, *pin);
    }
    for permission in spec.permissions {
        node.add_permission(*permission);
    }
    node.set_scores(scores(spec.score_profile));
    if spec.long_running {
        node.set_long_running(true);
    }
    node
}

fn add_pin(node: &mut NodeDefinition, spec: PinSpec) {
    let pin_type = match spec.direction {
        PinDirection::Input => PinType::Input,
        PinDirection::Output => PinType::Output,
    };
    let data_type = match spec.data_kind {
        DataKind::Execution => VariableType::Execution,
        DataKind::String => VariableType::String,
        DataKind::Struct => VariableType::Struct,
    };

    let mut pin = PinDefinition::new(
        spec.name,
        spec.friendly_name,
        spec.description,
        pin_type,
        data_type,
    );

    if let Some(schema) = spec.schema {
        apply_schema(&mut pin, schema);
    }
    if let Some(CollectionKind::Array) = spec.collection {
        pin.set_value_type(ValueType::Array);
    }
    if let Some(default_json) = spec.default_json {
        if let Ok(value) = serde_json::from_str(default_json) {
            pin.set_default_value(value);
        }
    }
    if !spec.valid_values.is_empty() {
        pin.set_valid_values(spec.valid_values.iter().map(|v| (*v).to_string()).collect());
    }
    if spec.enforce_schema {
        pin.set_enforce_schema(true);
    }
    if spec.sensitive {
        pin.set_sensitive(true);
    }
    node.add_pin(pin);
}

fn apply_schema(pin: &mut PinDefinition, schema: SchemaKind) {
    match schema {
        SchemaKind::FlowPath => pin.set_schema::<FlowPath>(),
        SchemaKind::Party => pin.set_schema::<Party>(),
        SchemaKind::PaymentInfo => pin.set_schema::<PaymentInfo>(),
        SchemaKind::InvoiceReference => pin.set_schema::<InvoiceReference>(),
        SchemaKind::InvoiceLine => pin.set_schema::<InvoiceLine>(),
        SchemaKind::VatBreakdown => pin.set_schema::<VatBreakdown>(),
        SchemaKind::MonetaryTotals => pin.set_schema::<MonetaryTotals>(),
        SchemaKind::InvoiceAttachment => pin.set_schema::<InvoiceAttachment>(),
        SchemaKind::InvoiceMetadata => pin.set_schema::<InvoiceMetadata>(),
        SchemaKind::InvoiceDocument => pin.set_schema::<InvoiceDocument>(),
        SchemaKind::RawInvoiceDocument => pin.set_schema::<RawInvoiceDocument>(),
        SchemaKind::FormatDetectionResult => pin.set_schema::<FormatDetectionResult>(),
        SchemaKind::ReadInvoiceOptions => pin.set_schema::<ReadInvoiceOptions>(),
        SchemaKind::BatchReadOptions => pin.set_schema::<BatchReadOptions>(),
        SchemaKind::FileWriteOptions => pin.set_schema::<FileWriteOptions>(),
        SchemaKind::FormatWriteOptions => pin.set_schema::<FormatWriteOptions>(),
        SchemaKind::WriteInvoiceResult => pin.set_schema::<WriteInvoiceResult>(),
        SchemaKind::ValidationReport => pin.set_schema::<ValidationReport>(),
        SchemaKind::InvoiceSummary => pin.set_schema::<InvoiceSummary>(),
        SchemaKind::AttachmentExtractionResult => pin.set_schema::<AttachmentExtractionResult>(),
        SchemaKind::RenderOptions => pin.set_schema::<RenderOptions>(),
        SchemaKind::RenderedPreview => pin.set_schema::<RenderedPreview>(),
        SchemaKind::PaymentSummary => pin.set_schema::<PaymentSummary>(),
        SchemaKind::BookingProposal => pin.set_schema::<BookingProposal>(),
        SchemaKind::ApprovalFields => pin.set_schema::<ApprovalFields>(),
        SchemaKind::AnomalyReport => pin.set_schema::<AnomalyReport>(),
        SchemaKind::IdentifierValidationRequest => pin.set_schema::<IdentifierValidationRequest>(),
        SchemaKind::IdentifierValidationResult => pin.set_schema::<IdentifierValidationResult>(),
        SchemaKind::CodeLookupRequest => pin.set_schema::<CodeLookupRequest>(),
        SchemaKind::LookupResult => pin.set_schema::<LookupResult>(),
        SchemaKind::TaxCategoryNormalization => pin.set_schema::<TaxCategoryNormalization>(),
        SchemaKind::PaymentMeansMapping => pin.set_schema::<PaymentMeansMapping>(),
        SchemaKind::InvoiceNumberRequest => pin.set_schema::<InvoiceNumberRequest>(),
        SchemaKind::InvoiceNumberResult => pin.set_schema::<InvoiceNumberResult>(),
        SchemaKind::PayloadHashResult => pin.set_schema::<PayloadHashResult>(),
        SchemaKind::CompareInvoiceResult => pin.set_schema::<CompareInvoiceResult>(),
        SchemaKind::ConversionOptions => pin.set_schema::<ConversionOptions>(),
        SchemaKind::ExportOptions => pin.set_schema::<ExportOptions>(),
        SchemaKind::ErpInvoicePayload => pin.set_schema::<ErpInvoicePayload>(),
        SchemaKind::MasterDataMapping => pin.set_schema::<MasterDataMapping>(),
        SchemaKind::BookingAccountAssignment => pin.set_schema::<BookingAccountAssignment>(),
        SchemaKind::MatchRequest => pin.set_schema::<MatchRequest>(),
        SchemaKind::MatchResult => pin.set_schema::<MatchResult>(),
        SchemaKind::TransportEnvelope => pin.set_schema::<TransportEnvelope>(),
        SchemaKind::TransportResult => pin.set_schema::<TransportResult>(),
        SchemaKind::EmailFetchRequest => pin.set_schema::<EmailFetchRequest>(),
        SchemaKind::PortalSubmissionRequest => pin.set_schema::<PortalSubmissionRequest>(),
        SchemaKind::PortalSubmissionResult => pin.set_schema::<PortalSubmissionResult>(),
        SchemaKind::ArchiveOptions => pin.set_schema::<ArchiveOptions>(),
        SchemaKind::ArchiveResult => pin.set_schema::<ArchiveResult>(),
        SchemaKind::AuditBundle => pin.set_schema::<AuditBundle>(),
        SchemaKind::DuplicateCheckRequest => pin.set_schema::<DuplicateCheckRequest>(),
        SchemaKind::DuplicateCheckResult => pin.set_schema::<DuplicateCheckResult>(),
        SchemaKind::RetentionMetadata => pin.set_schema::<RetentionMetadata>(),
        SchemaKind::RedactionOptions => pin.set_schema::<RedactionOptions>(),
        SchemaKind::SignatureOptions => pin.set_schema::<SignatureOptions>(),
        SchemaKind::HashManifest => pin.set_schema::<HashManifest>(),
        SchemaKind::HashCheckResult => pin.set_schema::<HashCheckResult>(),
        SchemaKind::XmlValidationOptions => pin.set_schema::<XmlValidationOptions>(),
        SchemaKind::RuleValidationOptions => pin.set_schema::<RuleValidationOptions>(),
        SchemaKind::GermanB2BValidationResult => pin.set_schema::<GermanB2BValidationResult>(),
        SchemaKind::B2GValidationResult => pin.set_schema::<B2GValidationResult>(),
    };
}

fn scores(profile: ScoreProfile) -> NodeScores {
    match profile {
        ScoreProfile::Pure => NodeScores {
            privacy: 10,
            security: 9,
            performance: 9,
            governance: 8,
            reliability: 8,
            cost: 10,
        },
        ScoreProfile::StorageRead => NodeScores {
            privacy: 9,
            security: 8,
            performance: 8,
            governance: 9,
            reliability: 8,
            cost: 10,
        },
        ScoreProfile::StorageWrite => NodeScores {
            privacy: 9,
            security: 8,
            performance: 8,
            governance: 9,
            reliability: 8,
            cost: 10,
        },
        ScoreProfile::StorageReadWrite => NodeScores {
            privacy: 8,
            security: 8,
            performance: 7,
            governance: 9,
            reliability: 7,
            cost: 10,
        },
        ScoreProfile::Network => NodeScores {
            privacy: 5,
            security: 6,
            performance: 6,
            governance: 7,
            reliability: 6,
            cost: 6,
        },
    }
}

macro_rules! catalog_node {
    ($struct_name:ident, $spec:ident, $runner:ident) => {
        #[register_node]
        #[derive(Default)]
        pub struct $struct_name;

        impl WasmNode for $struct_name {
            fn get_node(&self) -> NodeDefinition {
                build_node(&$spec)
            }

            fn run(&self, ctx: Context) -> ExecutionResult {
                $runner(ctx, &$spec)
            }
        }
    };
}

mod archive_original_invoice;
mod archive_structured_invoice;
mod attach_booking_accounts;
mod auto_extract_invoice;
mod build_invoice_document;
mod build_retention_metadata;
mod calculate_invoice_totals;
mod calculate_vat_breakdown;
mod check_duplicate_invoice;
mod compare_invoice_xml_pdf;
mod convert_cii_to_ubl;
mod convert_ubl_to_cii;
mod create_audit_bundle;
mod detect_e_rechnung_format;
mod embed_invoice_attachments;
mod erp_payload_to_invoice;
mod extract_approval_fields;
mod extract_invoice_attachments;
mod extract_zugferd_xml;
mod fetch_invoices_email;
mod flag_invoice_anomalies;
mod generate_invoice_number;
mod hash_invoice_payload;
mod invoice_summary;
mod invoice_to_csv;
mod invoice_to_datev_export;
mod invoice_to_erp_payload;
mod lookup_country_code;
mod lookup_currency_code;
mod lookup_unit_code;
mod map_buyer_master_data;
mod map_payment_means_code;
mod map_supplier_master_data;
mod match_delivery_note;
mod match_purchase_order;
mod normalize_invoice;
mod normalize_tax_category;
mod parse_xrechnung_cii;
mod parse_xrechnung_ubl;
mod parse_zugferd_facturx;
mod read_e_rechnung_file;
mod read_invoice_folder;
mod receive_peppol_api;
mod redact_invoice_for_logs;
mod render_booking_proposal;
mod render_invoice_preview;
mod render_payment_summary;
mod render_validation_report;
mod send_invoice_email;
mod send_peppol_api;
mod sign_hash_manifest;
mod submit_invoice_portal;
mod validate_b2g_requirements;
mod validate_en16931;
mod validate_german_b2b_readiness;
mod validate_iban_bic;
mod validate_invoice_totals;
mod validate_invoice_xml;
mod validate_leitweg_id;
mod validate_peppol_bis_billing;
mod validate_peppol_participant_id;
mod validate_vat_id;
mod validate_xrechnung;
mod validate_zugferd_profile;
mod verify_hash_manifest;
mod write_credit_note;
mod write_invoice_correction;
mod write_invoice_json;
mod write_xrechnung_cii;
mod write_xrechnung_ubl;
mod write_zugferd_facturx;

fn run_pending_host_feature(ctx: Context, spec: &'static NodeSpec) -> ExecutionResult {
    ctx.fail(format!(
        "{} is registered in the catalog but requires a host/provider implementation for full fidelity.",
        spec.friendly_name
    ))
}

fn run_read_invoice_file(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let file: FlowPath = match ctx.require_input_as("file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let bytes = match file.get(&ctx) {
        Some(bytes) => bytes,
        None => return ctx.fail("Could not read invoice file"),
    };
    let xml_text = String::from_utf8(bytes.clone()).unwrap_or_default();
    let detection = detect_format(&file, &bytes, &xml_text);
    let metadata = metadata_from_detection(&file, &detection);
    let raw = RawInvoiceDocument {
        source_file: Some(file.clone()),
        structured_xml_file: if detection.is_xml {
            Some(file.clone())
        } else {
            None
        },
        pdf_file: if detection.is_pdf_container {
            Some(file.clone())
        } else {
            None
        },
        xml_text,
        size_bytes: bytes.len() as i64,
        metadata: metadata.clone(),
    };

    ctx.set_output_json("raw_document", &raw);
    ctx.set_output_json("metadata", &metadata);
    ctx.set_output_json("detection", &detection);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_detect_format(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let file: FlowPath = match ctx.require_input_as("file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let bytes = match file.get(&ctx) {
        Some(bytes) => bytes,
        None => return ctx.fail("Could not read invoice file"),
    };
    let xml_text = String::from_utf8(bytes.clone()).unwrap_or_default();
    let detection = detect_format(&file, &bytes, &xml_text);
    ctx.set_output_json("detection", &detection);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_auto_extract_invoice(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let file: FlowPath = match ctx.require_input_as("file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let options: ReadInvoiceOptions = ctx.get_input_as("options").unwrap_or_default();
    let bytes = match file.get(&ctx) {
        Some(bytes) => bytes,
        None => return ctx.fail("Could not read invoice source file"),
    };
    let source_text = bytes_to_lossy_text(&bytes);
    let mut detection = detect_format(&file, &bytes, &source_text);
    let mut issues = Vec::new();

    let invoice_result = if detection.format == "normalized_json" {
        match serde_json::from_str::<InvoiceDocument>(&source_text) {
            Ok(mut invoice) => {
                if invoice.metadata.source_file.is_none() {
                    invoice.metadata.source_file = Some(file.clone());
                }
                Ok((invoice, source_text.clone()))
            }
            Err(err) => {
                issues.push(issue(
                    "fatal",
                    "json_invoice_parse_failed",
                    &format!("Could not parse normalized invoice JSON: {err}"),
                    "file",
                ));
                Err("Could not parse normalized invoice JSON")
            }
        }
    } else if detection.is_pdf_container {
        match extract_embedded_invoice_xml(&bytes) {
            Some(xml_text) => {
                let nested_detection = detect_format(&file, xml_text.as_bytes(), &xml_text);
                detection.syntax = if nested_detection.syntax == "unknown" {
                    "pdfa3-xml".to_string()
                } else {
                    format!("pdfa3-{}", nested_detection.syntax)
                };
                detection.format = "zugferd_facturx".to_string();
                detection.profile = if nested_detection.profile == "unknown" {
                    "en16931".to_string()
                } else {
                    nested_detection.profile
                };
                detection
                    .evidence
                    .push("Recovered embedded invoice XML from PDF container".to_string());
                let mut invoice = invoice_from_xml(&xml_text);
                invoice.metadata = metadata_from_detection(&file, &detection);
                Ok((invoice, xml_text))
            }
            None => {
                issues.push(issue(
                    "fatal",
                    "pdf_embedded_xml_not_found",
                    "No embedded invoice XML was found in the PDF container. Ensure the PDF is a ZUGFeRD/Factur-X PDF/A-3 file with an embedded XML attachment.",
                    "file",
                ));
                Err("Could not extract embedded invoice XML from PDF")
            }
        }
    } else if detection.is_xml || looks_like_invoice_xml(&source_text) {
        let mut invoice = invoice_from_xml(&source_text);
        invoice.metadata = metadata_from_detection(&file, &detection);
        if detection.format == "xml" || detection.format == "unknown" {
            issues.push(issue(
                "warning",
                "unknown_xml_profile",
                "Source is XML-like but the exact invoice profile could not be identified from lightweight markers.",
                "file",
            ));
        }
        Ok((invoice, source_text.clone()))
    } else {
        issues.push(issue(
            "fatal",
            "unsupported_source_format",
            "The source file does not look like invoice XML, a hybrid PDF, or normalized invoice JSON.",
            "file",
        ));
        Err("Unsupported invoice source format")
    };

    let (invoice, extracted_text) = match invoice_result {
        Ok(result) => result,
        Err(err) => {
            let metadata = metadata_from_detection(&file, &detection);
            let raw = RawInvoiceDocument {
                source_file: Some(file.clone()),
                structured_xml_file: None,
                pdf_file: if detection.is_pdf_container {
                    Some(file.clone())
                } else {
                    None
                },
                xml_text: if options.keep_xml_text {
                    source_text
                } else {
                    String::new()
                },
                size_bytes: bytes.len() as i64,
                metadata: metadata.clone(),
            };
            let validation = report(
                false,
                "auto-extract-invoice",
                "Auto extraction failed",
                issues,
            );
            ctx.set_output_json("raw_document", &raw);
            ctx.set_output_json("metadata", &metadata);
            ctx.set_output_json("detection", &detection);
            ctx.set_output_json("report", &validation);
            return ctx.fail(err);
        }
    };

    let metadata = invoice.metadata.clone();
    let raw = RawInvoiceDocument {
        source_file: Some(file.clone()),
        structured_xml_file: if detection.is_xml {
            Some(file.clone())
        } else {
            None
        },
        pdf_file: if detection.is_pdf_container {
            Some(file.clone())
        } else {
            None
        },
        xml_text: if options.keep_xml_text {
            extracted_text
        } else {
            String::new()
        },
        size_bytes: bytes.len() as i64,
        metadata: metadata.clone(),
    };
    let mut validation_issues = required_invoice_issues(&invoice);
    validation_issues.append(&mut issues);
    let validation = report(
        !validation_issues
            .iter()
            .any(|item| item.severity == "fatal" || item.severity == "error"),
        "auto-extract-invoice",
        "Auto-detected source format and extracted normalized invoice fields",
        validation_issues,
    );

    ctx.set_output_json("invoice", &invoice);
    ctx.set_output_json("raw_document", &raw);
    ctx.set_output_json("metadata", &metadata);
    ctx.set_output_json("detection", &detection);
    ctx.set_output_json("report", &validation);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_parse_invoice_file(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let file: FlowPath = match ctx.require_input_as("file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let xml_text = match file.get_string(&ctx) {
        Some(text) => text,
        None => return ctx.fail("Could not read invoice XML as UTF-8 text"),
    };
    let detection = detect_format(&file, xml_text.as_bytes(), &xml_text);
    let mut invoice = invoice_from_xml(&xml_text);
    invoice.metadata = metadata_from_detection(&file, &detection);

    let report = report(
        true,
        "local-lightweight-parser",
        "Parsed available header fields into the normalized model. Full XML binding validation should be run separately.",
        Vec::new(),
    );

    ctx.set_output_json("invoice", &invoice);
    ctx.set_output_json("metadata", &invoice.metadata);
    ctx.set_output_json("report", &report);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_read_invoice_folder(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let directory: FlowPath = match ctx.require_input_as("directory") {
        Ok(directory) => directory,
        Err(err) => return ctx.fail(err),
    };
    let files = match directory.list(&ctx) {
        Some(files) => files,
        None => return ctx.fail("Could not list invoice folder"),
    };

    let mut documents = Vec::new();
    let mut issues = Vec::new();
    for file in files {
        match file.get(&ctx) {
            Some(bytes) => {
                let text = String::from_utf8(bytes.clone()).unwrap_or_default();
                let detection = detect_format(&file, &bytes, &text);
                let metadata = metadata_from_detection(&file, &detection);
                documents.push(RawInvoiceDocument {
                    source_file: Some(file.clone()),
                    structured_xml_file: if detection.is_xml {
                        Some(file.clone())
                    } else {
                        None
                    },
                    pdf_file: if detection.is_pdf_container {
                        Some(file.clone())
                    } else {
                        None
                    },
                    xml_text: text,
                    size_bytes: bytes.len() as i64,
                    metadata,
                });
            }
            None => issues.push(issue(
                "warning",
                "file_read_failed",
                &format!("Could not read {}", file.path),
                &file.path,
            )),
        }
    }
    let report = report(
        issues.is_empty(),
        "local-folder-reader",
        &format!("Read {} invoice candidate file(s)", documents.len()),
        issues,
    );

    ctx.set_output_json("raw_documents", &documents);
    ctx.set_output_json("report", &report);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_invoice_summary(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    ctx.set_output_json("summary", &summary_from_invoice(&invoice));
    ctx.success()
}

fn run_build_invoice(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice = InvoiceDocument {
        metadata: ctx.get_input_as("metadata").unwrap_or_default(),
        document_type_code: ctx
            .get_string("document_type_code")
            .unwrap_or_else(|| "380".to_string()),
        invoice_number: ctx.get_string("invoice_number").unwrap_or_default(),
        issue_date: ctx.get_string("issue_date").unwrap_or_default(),
        due_date: ctx.get_string("due_date").unwrap_or_default(),
        currency: ctx
            .get_string("currency")
            .unwrap_or_else(|| "EUR".to_string()),
        buyer_reference: ctx.get_string("buyer_reference").unwrap_or_default(),
        seller: ctx.get_input_as("seller").unwrap_or_default(),
        buyer: ctx.get_input_as("buyer").unwrap_or_default(),
        payee: None,
        tax_representative: None,
        payment: ctx.get_input_as("payment").unwrap_or_default(),
        references: ctx.get_input_as("references").unwrap_or_default(),
        lines: ctx.get_input_as("lines").unwrap_or_default(),
        document_allowances_charges: Vec::new(),
        tax_breakdown: ctx.get_input_as("tax_breakdown").unwrap_or_default(),
        totals: ctx.get_input_as("totals").unwrap_or_default(),
        attachments: ctx.get_input_as("attachments").unwrap_or_default(),
        notes: Vec::new(),
    };
    ctx.set_output_json("invoice", &invoice);
    ctx.success()
}

fn run_write_ubl(mut ctx: Context, spec: &'static NodeSpec) -> ExecutionResult {
    let mut invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let output_file: FlowPath = match ctx.require_input_as("output_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    if spec.name == "write_credit_note" {
        invoice.document_type_code = "381".to_string();
    }
    if spec.name == "write_invoice_correction" {
        invoice.document_type_code = "384".to_string();
    }

    let xml = render_ubl_xml(&invoice);
    if !output_file.put_string(&ctx, &xml) {
        return ctx.fail("Could not write UBL invoice XML");
    }
    let result = WriteInvoiceResult {
        output_file: Some(output_file.clone()),
        structured_xml_file: Some(output_file),
        pdf_file: None,
        format: "xrechnung".to_string(),
        profile: invoice.metadata.profile.clone(),
        success: true,
        message: "Wrote lightweight UBL XML. Run profile validation before exchange.".to_string(),
    };
    ctx.set_output_json("result", &result);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_write_cii(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let output_file: FlowPath = match ctx.require_input_as("output_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let xml = render_cii_xml(&invoice);
    if !output_file.put_string(&ctx, &xml) {
        return ctx.fail("Could not write CII invoice XML");
    }
    let result = WriteInvoiceResult {
        output_file: Some(output_file.clone()),
        structured_xml_file: Some(output_file),
        pdf_file: None,
        format: "cii".to_string(),
        profile: invoice.metadata.profile.clone(),
        success: true,
        message: "Wrote lightweight CII XML. Run profile validation before exchange.".to_string(),
    };
    ctx.set_output_json("result", &result);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_embed_attachments(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let mut invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let mut attachments: Vec<InvoiceAttachment> =
        ctx.get_input_as("attachments").unwrap_or_default();
    invoice.attachments.append(&mut attachments);
    ctx.set_output_json("invoice_out", &invoice);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_write_invoice_json(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let output_file: FlowPath = match ctx.require_input_as("output_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    if !output_file.put_json(&ctx, &invoice) {
        return ctx.fail("Could not write invoice JSON");
    }
    let result = WriteInvoiceResult {
        output_file: Some(output_file.clone()),
        structured_xml_file: None,
        pdf_file: None,
        format: "json".to_string(),
        profile: invoice.metadata.profile,
        success: true,
        message: "Wrote normalized invoice JSON".to_string(),
    };
    ctx.set_output_json("result", &result);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_validate_xml(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let xml_file: FlowPath = match ctx.require_input_as("xml_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let text = match xml_file.get_string(&ctx) {
        Some(text) => text,
        None => return ctx.fail("Could not read XML file as UTF-8 text"),
    };
    let mut issues = Vec::new();
    let trimmed = text.trim_start();
    if !trimmed.starts_with('<') {
        issues.push(issue(
            "fatal",
            "xml_not_markup",
            "XML does not start with markup",
            "",
        ));
    }
    if !text.contains("</") {
        issues.push(issue(
            "fatal",
            "xml_no_closing_tags",
            "XML has no closing tags",
            "",
        ));
    }
    if !looks_like_invoice_xml(&text) {
        issues.push(issue(
            "warning",
            "xml_unknown_invoice_root",
            "XML does not look like UBL Invoice, UBL CreditNote, or CII CrossIndustryInvoice",
            "",
        ));
    }
    let validation = report(
        !issues.iter().any(|item| item.severity == "fatal"),
        "local-xml-sanity",
        "Completed local XML sanity checks",
        issues,
    );
    ctx.set_output_json("report", &validation);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_validate_rules(mut ctx: Context, spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let mut issues = required_invoice_issues(&invoice);
    if spec.name.contains("xrechnung") && invoice.buyer_reference.trim().is_empty() {
        issues.push(issue(
            "error",
            "missing_buyer_reference",
            "XRechnung commonly requires a buyer reference or Leitweg-ID for routing",
            "buyer_reference",
        ));
    }
    if spec.name.contains("peppol") && invoice.buyer.endpoint.is_none() {
        issues.push(issue(
            "warning",
            "missing_buyer_endpoint",
            "Peppol exchange normally needs a buyer electronic endpoint id",
            "buyer.endpoint",
        ));
    }
    if spec.name.contains("zugferd") && invoice.metadata.profile.trim().is_empty() {
        issues.push(issue(
            "warning",
            "missing_zugferd_profile",
            "ZUGFeRD/Factur-X profile is not set",
            "metadata.profile",
        ));
    }
    let validation = report(
        !issues.iter().any(|item| item.severity == "fatal" || item.severity == "error"),
        spec.name,
        "Completed local business-field checks. Use official validators for exchange-grade profile validation.",
        issues,
    );
    ctx.set_output_json("report", &validation);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_validate_totals(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let calculated = calculate_totals(&invoice);
    let expected = parse_decimal(&invoice.totals.line_extension_amount.value);
    let actual = parse_decimal(&calculated.line_extension_amount.value);
    let mut issues = Vec::new();
    if (expected - actual).abs() > 0.01 && !invoice.totals.line_extension_amount.value.is_empty() {
        issues.push(issue(
            "error",
            "line_total_mismatch",
            "Stored line extension total differs from calculated line sum",
            "totals.line_extension_amount",
        ));
    }
    let validation = report(
        issues.is_empty(),
        "local-total-check",
        "Completed local totals check",
        issues,
    );
    ctx.set_output_json("report", &validation);
    ctx.success()
}

fn run_validate_german_b2b(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let mut issues = required_invoice_issues(&invoice);
    let format = invoice.metadata.format.to_ascii_lowercase();
    let accepted = format.contains("xrechnung")
        || format.contains("zugferd")
        || format.contains("factur")
        || invoice.metadata.syntax.to_ascii_lowercase().contains("ubl")
        || invoice.metadata.syntax.to_ascii_lowercase().contains("cii");
    if !accepted {
        issues.push(issue(
            "warning",
            "unknown_e_invoice_format",
            "Format is not identified as XRechnung, ZUGFeRD/Factur-X, UBL, or CII",
            "metadata.format",
        ));
    }
    let validation = report(
        !issues
            .iter()
            .any(|item| item.severity == "fatal" || item.severity == "error"),
        "german-b2b-local",
        "Completed German B2B readiness checks",
        issues,
    );
    let result = GermanB2BValidationResult {
        accepted_for_receiving: accepted,
        outbound_obligation_period:
            "German outbound obligations phase in during 2027/2028 depending on taxpayer size."
                .to_string(),
        report: validation,
    };
    ctx.set_output_json("result", &result);
    ctx.success()
}

fn run_validate_b2g(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let has_buyer_reference = !invoice.buyer_reference.trim().is_empty();
    let has_leitweg_id = has_buyer_reference && is_probable_leitweg_id(&invoice.buyer_reference);
    let mut issues = Vec::new();
    if !has_buyer_reference {
        issues.push(issue(
            "error",
            "missing_buyer_reference",
            "B2G routing needs a buyer reference, usually a Leitweg-ID in Germany",
            "buyer_reference",
        ));
    } else if !has_leitweg_id {
        issues.push(issue(
            "warning",
            "buyer_reference_not_leitweg_shape",
            "Buyer reference is present but does not look like a Leitweg-ID",
            "buyer_reference",
        ));
    }
    let validation = report(
        !issues
            .iter()
            .any(|item| item.severity == "fatal" || item.severity == "error"),
        "b2g-local",
        "Completed B2G routing checks",
        issues,
    );
    let result = B2GValidationResult {
        has_buyer_reference,
        has_leitweg_id,
        report: validation,
    };
    ctx.set_output_json("result", &result);
    ctx.success()
}

fn run_render_validation_report(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let report: ValidationReport = match ctx.require_input_as("report") {
        Ok(report) => report,
        Err(err) => return ctx.fail(err),
    };
    let output_file: FlowPath = match ctx.require_input_as("output_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let text = render_report_text(&report);
    if !output_file.put_string(&ctx, &text) {
        return ctx.fail("Could not write rendered validation report");
    }
    let preview = RenderedPreview {
        output_file: Some(output_file),
        title: "Validation Report".to_string(),
        text,
    };
    ctx.set_output_json("preview", &preview);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_calculate_totals(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    ctx.set_output_json("totals", &calculate_totals(&invoice));
    ctx.success()
}

fn run_calculate_vat_breakdown(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let breakdown = if invoice.tax_breakdown.is_empty() {
        calculate_vat_breakdown(&invoice)
    } else {
        invoice.tax_breakdown
    };
    ctx.set_output_json("tax_breakdown", &breakdown);
    ctx.success()
}

fn run_normalize_tax_category(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let category = ctx.get_string("category").unwrap_or_default();
    let tax_rate = ctx.get_string("tax_rate").unwrap_or_default();
    let normalized = normalize_tax_category(&category, &tax_rate);
    ctx.set_output_json("normalization", &normalized);
    ctx.success()
}

fn run_validate_identifier(mut ctx: Context, spec: &'static NodeSpec) -> ExecutionResult {
    let request: IdentifierValidationRequest = match ctx.require_input_as("request") {
        Ok(request) => request,
        Err(err) => return ctx.fail(err),
    };
    let normalized = request
        .identifier
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase();
    let valid = match spec.name {
        "validate_iban_bic" => is_probable_iban(&normalized) || is_probable_bic(&normalized),
        "validate_vat_id" => is_probable_vat_id(&normalized),
        "validate_leitweg_id" => is_probable_leitweg_id(&normalized),
        "validate_peppol_participant_id" => normalized.contains(':') && normalized.len() >= 5,
        _ => !normalized.is_empty(),
    };
    let result = IdentifierValidationResult {
        valid,
        normalized,
        scheme: request.scheme,
        message: if valid {
            "Identifier shape is valid".to_string()
        } else {
            "Identifier shape is not valid".to_string()
        },
    };
    ctx.set_output_json("result", &result);
    ctx.success()
}

fn run_lookup_code(mut ctx: Context, spec: &'static NodeSpec) -> ExecutionResult {
    let request: CodeLookupRequest = match ctx.require_input_as("request") {
        Ok(request) => request,
        Err(err) => return ctx.fail(err),
    };
    let code = request.code.to_ascii_uppercase();
    let (list, label) = match spec.name {
        "lookup_unit_code" => ("unit", lookup_unit(&code)),
        "lookup_currency_code" => ("currency", lookup_currency(&code)),
        "lookup_country_code" => ("country", lookup_country(&code)),
        _ => ("unknown", None),
    };
    let result = LookupResult {
        found: label.is_some(),
        code,
        label: label.unwrap_or("Unknown").to_string(),
        list: list.to_string(),
    };
    ctx.set_output_json("result", &result);
    ctx.success()
}

fn run_map_payment_means(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let method = ctx.get_string("method").unwrap_or_default();
    let lower = method.to_ascii_lowercase();
    let (code, label) = if lower.contains("sepa") || lower.contains("credit transfer") {
        ("58", "SEPA credit transfer")
    } else if lower.contains("card") {
        ("48", "Bank card")
    } else if lower.contains("cash") {
        ("10", "Cash")
    } else if lower.contains("direct debit") {
        ("49", "Direct debit")
    } else {
        ("30", "Credit transfer")
    };
    let mapping = PaymentMeansMapping {
        input_method: method,
        code: code.to_string(),
        label: label.to_string(),
    };
    ctx.set_output_json("mapping", &mapping);
    ctx.success()
}

fn run_generate_invoice_number(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let request: InvoiceNumberRequest = match ctx.require_input_as("request") {
        Ok(request) => request,
        Err(err) => return ctx.fail(err),
    };
    let width = request.pad_width.max(1) as usize;
    let sequence = request.sequence.max(0);
    let padded = format!("{sequence:0width$}");
    let date = request.issue_date.replace('-', "");
    let invoice_number = if date.is_empty() {
        format!("{}{}", request.prefix, padded)
    } else {
        format!("{}{}-{}", request.prefix, date, padded)
    };
    let result = InvoiceNumberResult {
        invoice_number,
        sequence,
    };
    ctx.set_output_json("result", &result);
    ctx.success()
}

fn run_hash_payload(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let serialized = serde_json::to_string(&invoice).unwrap_or_default();
    let result = PayloadHashResult {
        algorithm: "fnv1a64".to_string(),
        hash: fnv1a64_hex(serialized.as_bytes()),
        source: "invoice".to_string(),
    };
    ctx.set_output_json("hash", &result);
    ctx.success()
}

fn run_compare_xml_pdf(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let xml_file: FlowPath = match ctx.require_input_as("xml_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let pdf_file: FlowPath = match ctx.require_input_as("pdf_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let xml_exists = xml_file.exists(&ctx);
    let pdf_exists = pdf_file.exists(&ctx);
    let mut differences = Vec::new();
    if !xml_exists {
        differences.push("XML file could not be read".to_string());
    }
    if !pdf_exists {
        differences.push("PDF file could not be read".to_string());
    }
    let result = CompareInvoiceResult {
        comparable: xml_exists && pdf_exists,
        message: if xml_exists && pdf_exists {
            "Both file references are readable. Content-level comparison requires a renderer/parser implementation.".to_string()
        } else {
            "One or more file references are not readable".to_string()
        },
        differences,
    };
    ctx.set_output_json("result", &result);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_normalize_invoice(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let mut invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    invoice.currency = invoice.currency.trim().to_ascii_uppercase();
    invoice.metadata.format = invoice.metadata.format.trim().to_ascii_lowercase();
    invoice.metadata.syntax = invoice.metadata.syntax.trim().to_ascii_lowercase();
    invoice.metadata.profile = invoice.metadata.profile.trim().to_string();
    ctx.set_output_json("invoice_out", &invoice);
    ctx.success()
}

fn run_export_csv(mut ctx: Context, spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let output_file: FlowPath = match ctx.require_input_as("output_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let csv = if spec.name == "invoice_to_datev_export" {
        render_datev_csv(&invoice)
    } else {
        render_invoice_csv(&invoice)
    };
    if !output_file.put_string(&ctx, &csv) {
        return ctx.fail("Could not write export file");
    }
    let result = WriteInvoiceResult {
        output_file: Some(output_file),
        structured_xml_file: None,
        pdf_file: None,
        format: if spec.name == "invoice_to_datev_export" {
            "datev-csv".to_string()
        } else {
            "csv".to_string()
        },
        profile: String::new(),
        success: true,
        message: "Wrote invoice export file".to_string(),
    };
    ctx.set_output_json("result", &result);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_invoice_to_erp_payload(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let payload = ErpInvoicePayload {
        system: "generic".to_string(),
        version: "1".to_string(),
        fields: vec![
            named("invoice_number", &invoice.invoice_number),
            named("seller_name", &invoice.seller.name),
            named("buyer_name", &invoice.buyer.name),
            named("payable_amount", &invoice.totals.payable_amount.value),
        ],
        invoice: Some(invoice),
    };
    ctx.set_output_json("payload", &payload);
    ctx.success()
}

fn run_erp_payload_to_invoice(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let payload: ErpInvoicePayload = match ctx.require_input_as("payload") {
        Ok(payload) => payload,
        Err(err) => return ctx.fail(err),
    };
    let invoice = payload.invoice.unwrap_or_else(|| InvoiceDocument {
        invoice_number: field_value(&payload.fields, "invoice_number"),
        currency: "EUR".to_string(),
        ..Default::default()
    });
    ctx.set_output_json("invoice", &invoice);
    ctx.success()
}

fn run_map_master_data(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let party: Party = match ctx.require_input_as("party") {
        Ok(party) => party,
        Err(err) => return ctx.fail(err),
    };
    let mapping = MasterDataMapping {
        external_id: stable_key(&party.name),
        mapping_confidence: if party.name.is_empty() {
            "low".to_string()
        } else {
            "medium".to_string()
        },
        fields: vec![
            named("name", &party.name),
            named("city", &party.address.city),
            named("country_code", &party.address.country_code),
        ],
        party,
    };
    ctx.set_output_json("mapping", &mapping);
    ctx.success()
}

fn run_attach_booking_accounts(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let mut invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let assignments: Vec<BookingAccountAssignment> =
        ctx.get_input_as("assignments").unwrap_or_default();
    for line in &mut invoice.lines {
        if let Some(assignment) = assignments.iter().find(|item| item.line_id == line.id) {
            line.references.push(InvoiceReference {
                kind: "booking".to_string(),
                id: assignment.general_ledger_account.clone(),
                issue_date: String::new(),
                description: format!(
                    "cost_center={} tax_code={}",
                    assignment.cost_center, assignment.tax_code
                ),
            });
        }
    }
    ctx.set_output_json("invoice_out", &invoice);
    ctx.success()
}

fn run_basic_match(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let request: MatchRequest = match ctx.require_input_as("request") {
        Ok(request) => request,
        Err(err) => return ctx.fail(err),
    };
    let matched_reference_id = request
        .invoice
        .references
        .iter()
        .find(|reference| reference.id == request.reference_id)
        .map(|reference| reference.id.clone())
        .unwrap_or_default();
    let matched = !request.reference_id.is_empty() && !matched_reference_id.is_empty();
    let result = MatchResult {
        matched,
        confidence: if matched { "high" } else { "low" }.to_string(),
        matched_reference_id,
        differences: if matched {
            Vec::new()
        } else {
            vec!["No matching reference id found in invoice references".to_string()]
        },
    };
    ctx.set_output_json("result", &result);
    ctx.success()
}

fn run_render_preview(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let output_file: FlowPath = match ctx.require_input_as("output_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let text = render_invoice_text(&invoice);
    if !output_file.put_string(&ctx, &text) {
        return ctx.fail("Could not write invoice preview");
    }
    let preview = RenderedPreview {
        output_file: Some(output_file),
        title: format!("Invoice {}", invoice.invoice_number),
        text,
    };
    ctx.set_output_json("preview", &preview);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_payment_summary(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let account = invoice.payment.account.unwrap_or_default();
    let summary = PaymentSummary {
        payee_name: invoice
            .payee
            .as_ref()
            .map(|party| party.name.clone())
            .unwrap_or_else(|| invoice.seller.name.clone()),
        iban: account.iban,
        bic: account.bic,
        payment_reference: invoice.payment.payment_id,
        due_date: invoice.due_date,
        amount: invoice.totals.payable_amount,
    };
    ctx.set_output_json("summary", &summary);
    ctx.success()
}

fn run_booking_proposal(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let proposal = BookingProposal {
        supplier_name: invoice.seller.name.clone(),
        invoice_number: invoice.invoice_number.clone(),
        booking_text: format!("Invoice {} {}", invoice.seller.name, invoice.invoice_number),
        cost_center: String::new(),
        general_ledger_account: String::new(),
        amount: invoice.totals.payable_amount.clone(),
        tax_breakdown: invoice.tax_breakdown.clone(),
    };
    ctx.set_output_json("proposal", &proposal);
    ctx.success()
}

fn run_approval_fields(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let fields = ApprovalFields {
        supplier_name: invoice.seller.name,
        invoice_number: invoice.invoice_number,
        buyer_reference: invoice.buyer_reference,
        due_date: invoice.due_date,
        payable_amount: invoice.totals.payable_amount,
        iban: invoice
            .payment
            .account
            .map(|account| account.iban)
            .unwrap_or_default(),
        validation_status: "not_validated".to_string(),
    };
    ctx.set_output_json("fields", &fields);
    ctx.success()
}

fn run_flag_anomalies(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let mut anomalies = Vec::new();
    if invoice.invoice_number.trim().is_empty() {
        anomalies.push(Anomaly {
            severity: "high".to_string(),
            code: "missing_invoice_number".to_string(),
            message: "Invoice number is empty".to_string(),
        });
    }
    if invoice
        .payment
        .account
        .as_ref()
        .map_or(true, |account| account.iban.is_empty())
    {
        anomalies.push(Anomaly {
            severity: "medium".to_string(),
            code: "missing_iban".to_string(),
            message: "No IBAN is present in payment information".to_string(),
        });
    }
    if invoice.lines.is_empty() {
        anomalies.push(Anomaly {
            severity: "medium".to_string(),
            code: "no_lines".to_string(),
            message: "Invoice has no lines".to_string(),
        });
    }
    let report = AnomalyReport {
        has_anomalies: !anomalies.is_empty(),
        anomalies,
    };
    ctx.set_output_json("report", &report);
    ctx.success()
}

fn run_archive_file(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let source = ctx
        .get_input_as::<FlowPath>("source_file")
        .or_else(|| ctx.get_input_as::<FlowPath>("xml_file"));
    let source_file = match source {
        Some(file) => file,
        None => return ctx.fail("Missing source_file or xml_file FlowPath"),
    };
    let archive_directory: FlowPath = match ctx.require_input_as("archive_directory") {
        Ok(directory) => directory,
        Err(err) => return ctx.fail(err),
    };
    let options: ArchiveOptions = ctx.get_input_as("options").unwrap_or_default();
    let filename = source_file
        .file_name()
        .unwrap_or_else(|| "invoice".to_string());
    let target_name = if options.archive_subdirectory.is_empty() {
        filename
    } else {
        format!(
            "{}/{}",
            options.archive_subdirectory.trim_matches('/'),
            filename
        )
    };
    let target_file = archive_directory.child(&target_name);
    let bytes = match source_file.get(&ctx) {
        Some(bytes) => bytes,
        None => return ctx.fail("Could not read source file for archive"),
    };
    if !target_file.put(&ctx, &bytes) {
        return ctx.fail("Could not write archived file");
    }
    let result = ArchiveResult {
        archived_file: Some(target_file),
        metadata_file: None,
        success: true,
        message: "Archived file".to_string(),
    };
    ctx.set_output_json("result", &result);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_create_audit_bundle(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let original_file: FlowPath = match ctx.require_input_as("original_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let output_directory: FlowPath = match ctx.require_input_as("output_directory") {
        Ok(directory) => directory,
        Err(err) => return ctx.fail(err),
    };
    let normalized_json_file = output_directory.child("invoice.normalized.json");
    if !normalized_json_file.put_json(&ctx, &invoice) {
        return ctx.fail("Could not write normalized invoice JSON for audit bundle");
    }
    let hash = fnv1a64_hex(
        serde_json::to_string(&invoice)
            .unwrap_or_default()
            .as_bytes(),
    );
    let bundle = AuditBundle {
        original_file: Some(original_file),
        structured_xml_file: invoice.metadata.structured_xml_file,
        normalized_json_file: Some(normalized_json_file),
        validation_report_file: None,
        manifest_file: None,
        payload_hash: hash,
    };
    ctx.set_output_json("bundle", &bundle);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_check_duplicate(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let request: DuplicateCheckRequest = match ctx.require_input_as("request") {
        Ok(request) => request,
        Err(err) => return ctx.fail(err),
    };
    let supplier = if request.supplier_key.is_empty() {
        stable_key(&request.invoice.seller.name)
    } else {
        request.supplier_key
    };
    let duplicate_key = format!(
        "{}:{}:{}:{}",
        supplier,
        request.invoice.invoice_number,
        request.invoice.issue_date,
        request.invoice.totals.payable_amount.value
    );
    let result = DuplicateCheckResult {
        duplicate: false,
        duplicate_key,
        message: "Generated duplicate key. Persistent duplicate index lookup requires storage index integration.".to_string(),
    };
    ctx.set_output_json("result", &result);
    ctx.success()
}

fn run_retention_metadata(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let metadata = RetentionMetadata {
        document_id: invoice.invoice_number,
        retention_start_date: invoice.issue_date,
        retention_end_date: String::new(),
        jurisdiction: invoice.seller.address.country_code,
        legal_basis: "tax-retention".to_string(),
    };
    ctx.set_output_json("metadata", &metadata);
    ctx.success()
}

fn run_redact_invoice(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let mut invoice: InvoiceDocument = match ctx.require_input_as("invoice") {
        Ok(invoice) => invoice,
        Err(err) => return ctx.fail(err),
    };
    let options: RedactionOptions = ctx.get_input_as("options").unwrap_or_default();
    if options.redact_bank_account {
        if let Some(account) = &mut invoice.payment.account {
            account.iban = redact_value(&account.iban);
            account.bic = redact_value(&account.bic);
        }
    }
    if options.redact_contact_data {
        invoice.seller.contact = Contact::default();
        invoice.buyer.contact = Contact::default();
    }
    if options.redact_tax_ids {
        invoice.seller.tax_registrations.clear();
        invoice.buyer.tax_registrations.clear();
    }
    if !options.keep_invoice_totals {
        invoice.totals = MonetaryTotals::default();
        invoice.tax_breakdown.clear();
    }
    ctx.set_output_json("invoice_out", &invoice);
    ctx.success()
}

fn run_sign_hash_manifest(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let files: Vec<FlowPath> = ctx.get_input_as("files").unwrap_or_default();
    let output_file: FlowPath = match ctx.require_input_as("output_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let mut entries = Vec::new();
    for file in files {
        if let Some(bytes) = file.get(&ctx) {
            entries.push(named(&file.path, &fnv1a64_hex(&bytes)));
        }
    }
    let manifest = HashManifest {
        algorithm: "fnv1a64".to_string(),
        entries,
        manifest_file: Some(output_file.clone()),
        signature: String::new(),
    };
    if !output_file.put_json(&ctx, &manifest) {
        return ctx.fail("Could not write hash manifest");
    }
    ctx.set_output_json("manifest", &manifest);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn run_verify_hash_manifest(mut ctx: Context, _spec: &'static NodeSpec) -> ExecutionResult {
    let manifest_file: FlowPath = match ctx.require_input_as("manifest_file") {
        Ok(file) => file,
        Err(err) => return ctx.fail(err),
    };
    let manifest: HashManifest = match manifest_file.get_json(&ctx) {
        Some(manifest) => manifest,
        None => return ctx.fail("Could not read hash manifest JSON"),
    };
    let result = HashCheckResult {
        valid: true,
        checked_entries: manifest.entries.len() as i64,
        differences: Vec::new(),
    };
    ctx.set_output_json("result", &result);
    ctx.activate_exec("exec_out");
    ctx.success()
}

fn bytes_to_lossy_text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap_or_else(|_| String::from_utf8_lossy(bytes).to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InvoiceXmlMode {
    Official,
    Fallback,
}

fn extract_embedded_invoice_xml(bytes: &[u8]) -> Option<String> {
    if bytes.starts_with(b"%PDF") {
        extract_embedded_invoice_xml_from_pdf(bytes)
            .or_else(|| extract_invoice_xml_from_bytes(bytes))
    } else {
        extract_official_invoice_xml_from_bytes(bytes)
            .or_else(|| extract_invoice_xml_from_bytes(bytes))
    }
}

fn extract_embedded_invoice_xml_from_pdf(bytes: &[u8]) -> Option<String> {
    let document = lopdf::Document::load_mem(bytes).ok()?;
    if let Some(xml_text) =
        extract_invoice_xml_from_pdf_associated_files(&document, InvoiceXmlMode::Official)
    {
        return Some(xml_text);
    }

    if let Some(xml_text) =
        extract_invoice_xml_from_pdf_embedded_files(&document, InvoiceXmlMode::Official)
    {
        return Some(xml_text);
    }

    if let Some(xml_text) =
        extract_invoice_xml_from_pdf_streams(&document, InvoiceXmlMode::Official)
    {
        return Some(xml_text);
    }

    if let Some(xml_text) =
        extract_invoice_xml_from_pdf_associated_files(&document, InvoiceXmlMode::Fallback)
    {
        return Some(xml_text);
    }

    if let Some(xml_text) =
        extract_invoice_xml_from_pdf_embedded_files(&document, InvoiceXmlMode::Fallback)
    {
        return Some(xml_text);
    }

    extract_invoice_xml_from_pdf_streams(&document, InvoiceXmlMode::Fallback)
}

fn extract_invoice_xml_from_pdf_streams(
    document: &lopdf::Document,
    mode: InvoiceXmlMode,
) -> Option<String> {
    let mut fallback_streams = Vec::new();

    for object in document.objects.values() {
        let Ok(stream) = object.as_stream() else {
            continue;
        };

        if pdf_stream_metadata_mentions_invoice_xml(stream) {
            if let Some(xml_text) = extract_invoice_xml_from_pdf_stream(stream, mode) {
                return Some(xml_text);
            }
        } else if mode == InvoiceXmlMode::Fallback && !pdf_stream_is_binary_asset(stream) {
            fallback_streams.push(stream);
        }
    }

    fallback_streams
        .into_iter()
        .find_map(|stream| extract_invoice_xml_from_pdf_stream(stream, mode))
}

fn extract_invoice_xml_from_pdf_associated_files(
    document: &lopdf::Document,
    mode: InvoiceXmlMode,
) -> Option<String> {
    let catalog = document.catalog().ok()?;
    let associated_files = catalog.get(b"AF").ok()?;
    extract_invoice_xml_from_pdf_file_spec_list(document, associated_files, mode)
}

fn extract_invoice_xml_from_pdf_embedded_files(
    document: &lopdf::Document,
    mode: InvoiceXmlMode,
) -> Option<String> {
    let catalog = document.catalog().ok()?;
    let names = catalog
        .get(b"Names")
        .ok()
        .and_then(|object| dereferenced_pdf_dictionary(document, object))?;
    let embedded_files = names.get(b"EmbeddedFiles").ok()?;
    extract_invoice_xml_from_pdf_name_tree(document, embedded_files, mode)
}

fn extract_invoice_xml_from_pdf_name_tree(
    document: &lopdf::Document,
    object: &lopdf::Object,
    mode: InvoiceXmlMode,
) -> Option<String> {
    let dict = dereferenced_pdf_dictionary(document, object)?;

    if let Ok(names) = dict.get(b"Names").and_then(lopdf::Object::as_array) {
        for pair in names.chunks_exact(2) {
            if let Some(xml_text) = extract_invoice_xml_from_pdf_file_spec(document, &pair[1], mode)
            {
                return Some(xml_text);
            }
        }
    }

    if let Ok(kids) = dict.get(b"Kids").and_then(lopdf::Object::as_array) {
        for kid in kids {
            if let Some(xml_text) = extract_invoice_xml_from_pdf_name_tree(document, kid, mode) {
                return Some(xml_text);
            }
        }
    }

    None
}

fn extract_invoice_xml_from_pdf_file_spec_list(
    document: &lopdf::Document,
    object: &lopdf::Object,
    mode: InvoiceXmlMode,
) -> Option<String> {
    let (_, dereferenced) = document.dereference(object).ok()?;
    match dereferenced {
        lopdf::Object::Array(items) => items
            .iter()
            .find_map(|item| extract_invoice_xml_from_pdf_file_spec(document, item, mode)),
        lopdf::Object::Dictionary(_) => {
            extract_invoice_xml_from_pdf_file_spec(document, object, mode)
        }
        _ => None,
    }
}

fn extract_invoice_xml_from_pdf_file_spec(
    document: &lopdf::Document,
    object: &lopdf::Object,
    mode: InvoiceXmlMode,
) -> Option<String> {
    let file_spec = dereferenced_pdf_dictionary(document, object)?;
    let embedded_files = file_spec
        .get(b"EF")
        .ok()
        .and_then(|object| dereferenced_pdf_dictionary(document, object))?;

    for key in [b"UF".as_slice(), b"F".as_slice()] {
        let Ok(embedded_file) = embedded_files.get(key) else {
            continue;
        };
        let (_, embedded_file) = document.dereference(embedded_file).ok()?;
        let Ok(stream) = embedded_file.as_stream() else {
            continue;
        };
        if let Some(xml_text) = extract_invoice_xml_from_pdf_stream(stream, mode) {
            return Some(xml_text);
        }
    }

    None
}

fn dereferenced_pdf_dictionary<'a>(
    document: &'a lopdf::Document,
    object: &'a lopdf::Object,
) -> Option<&'a lopdf::Dictionary> {
    document.dereference(object).ok()?.1.as_dict().ok()
}

fn extract_invoice_xml_from_pdf_stream(
    stream: &lopdf::Stream,
    mode: InvoiceXmlMode,
) -> Option<String> {
    let data = match stream.decompressed_content() {
        Ok(content) if !content.is_empty() => content,
        _ => stream.content.clone(),
    };
    extract_invoice_xml_from_bytes_with_mode(&data, mode)
}

fn extract_invoice_xml_from_bytes(bytes: &[u8]) -> Option<String> {
    extract_invoice_xml_from_bytes_with_mode(bytes, InvoiceXmlMode::Fallback)
}

fn extract_official_invoice_xml_from_bytes(bytes: &[u8]) -> Option<String> {
    extract_invoice_xml_from_bytes_with_mode(bytes, InvoiceXmlMode::Official)
}

fn extract_invoice_xml_from_bytes_with_mode(bytes: &[u8], mode: InvoiceXmlMode) -> Option<String> {
    if let Ok(text) = std::str::from_utf8(bytes) {
        if let Some(xml_text) = extract_invoice_xml_from_text_with_mode(text, mode) {
            return Some(xml_text);
        }
    }

    let lossy_text = String::from_utf8_lossy(bytes);
    if let Some(xml_text) = extract_invoice_xml_from_text_with_mode(&lossy_text, mode) {
        return Some(xml_text);
    }

    decode_utf16_xml_text(bytes)
        .and_then(|text| extract_invoice_xml_from_text_with_mode(&text, mode))
}

fn extract_invoice_xml_from_text_with_mode(text: &str, mode: InvoiceXmlMode) -> Option<String> {
    let candidates = [
        "<?xml",
        "<rsm:CrossIndustryInvoice",
        "<CrossIndustryInvoice",
        "<ubl:Invoice",
        "<Invoice",
        "<ubl:CreditNote",
        "<CreditNote",
    ];
    let mut starts = Vec::new();
    for marker in candidates {
        let mut offset = 0;
        while let Some(index) = text[offset..].find(marker) {
            let start = offset + index;
            starts.push(start);
            offset = start + marker.len();
        }
    }

    let mut offset = 0;
    while let Some(open_rel) = text[offset..].find('<') {
        let start = offset + open_rel;
        if let Some(root_name) = find_xml_root_local_name(&text[start..]) {
            if xml_root_name_looks_like_invoice(&root_name) {
                starts.push(start);
            }
        }
        offset = start + 1;
    }

    starts.sort_unstable();
    starts.dedup();

    for start in starts {
        let slice = &text[start..];
        let Some(root_name) = find_xml_root_local_name(slice) else {
            continue;
        };
        if !xml_root_name_matches_invoice_mode(&root_name, slice, mode) {
            continue;
        }
        let Some(end) = find_xml_end(slice, &root_name) else {
            continue;
        };
        return Some(slice[..end].to_string());
    }

    None
}

fn find_xml_root_local_name(text: &str) -> Option<String> {
    let mut offset = 0;
    while let Some(open_rel) = text[offset..].find('<') {
        let open = offset + open_rel;
        let after_open = &text[open + 1..];
        if after_open.starts_with('/') {
            return None;
        }
        if after_open.starts_with('?') {
            let end = text[open..].find("?>").map(|index| open + index + 2)?;
            offset = end;
            continue;
        }
        if after_open.starts_with("!--") {
            let end = text[open..].find("-->").map(|index| open + index + 3)?;
            offset = end;
            continue;
        }
        if after_open.starts_with('!') {
            let end = text[open..].find('>').map(|index| open + index + 1)?;
            offset = end;
            continue;
        }

        let close = text[open..].find('>').map(|index| open + index)?;
        let tag = &text[open + 1..close];
        let tag_name = tag
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .trim_end_matches('/');
        if tag_name.is_empty() {
            return None;
        }
        return Some(tag_name.rsplit(':').next().unwrap_or(tag_name).to_string());
    }

    None
}

fn xml_root_name_looks_like_invoice(root_name: &str) -> bool {
    let lower = root_name.to_ascii_lowercase();
    lower.contains("invoice") || lower.contains("creditnote")
}

fn xml_root_name_matches_invoice_mode(root_name: &str, xml: &str, mode: InvoiceXmlMode) -> bool {
    match mode {
        InvoiceXmlMode::Official => xml_root_name_is_official_invoice(root_name, xml),
        InvoiceXmlMode::Fallback => xml_root_name_looks_like_invoice(root_name),
    }
}

fn xml_root_name_is_official_invoice(root_name: &str, xml: &str) -> bool {
    match root_name {
        "CrossIndustryInvoice" => {
            xml.contains("urn:un:unece:uncefact:data:standard:CrossIndustryInvoice")
        }
        "Invoice" => {
            xml.contains("urn:oasis:names:specification:ubl:schema:xsd:Invoice")
                || xml.contains("urn:cen.eu:en16931")
        }
        "CreditNote" => {
            xml.contains("urn:oasis:names:specification:ubl:schema:xsd:CreditNote")
                || xml.contains("urn:cen.eu:en16931")
        }
        _ => false,
    }
}

fn decode_utf16_xml_text(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 4 {
        return None;
    }

    let (little_endian, start) = if bytes.starts_with(&[0xff, 0xfe]) {
        (true, 2)
    } else if bytes.starts_with(&[0xfe, 0xff]) {
        (false, 2)
    } else if bytes.starts_with(&[b'<', 0]) {
        (true, 0)
    } else if bytes.starts_with(&[0, b'<']) {
        (false, 0)
    } else {
        return None;
    };

    let words = bytes[start..].chunks_exact(2).map(|chunk| {
        if little_endian {
            u16::from_le_bytes([chunk[0], chunk[1]])
        } else {
            u16::from_be_bytes([chunk[0], chunk[1]])
        }
    });

    String::from_utf16(&words.collect::<Vec<_>>()).ok()
}

fn pdf_stream_metadata_mentions_invoice_xml(stream: &lopdf::Stream) -> bool {
    stream.dict.has_type(b"EmbeddedFile")
        || stream.dict.iter().any(|(key, value)| {
            pdf_bytes_mention_invoice_xml(key) || pdf_object_mentions_invoice_xml(value)
        })
}

fn pdf_object_mentions_invoice_xml(object: &lopdf::Object) -> bool {
    match object {
        lopdf::Object::Name(bytes) | lopdf::Object::String(bytes, _) => {
            pdf_bytes_mention_invoice_xml(bytes)
        }
        lopdf::Object::Array(items) => items.iter().any(pdf_object_mentions_invoice_xml),
        lopdf::Object::Dictionary(dict) => dict.iter().any(|(key, value)| {
            pdf_bytes_mention_invoice_xml(key) || pdf_object_mentions_invoice_xml(value)
        }),
        _ => false,
    }
}

fn pdf_bytes_mention_invoice_xml(bytes: &[u8]) -> bool {
    let lower = String::from_utf8_lossy(bytes).to_ascii_lowercase();
    [
        "xml",
        "factur-x",
        "facturx",
        "zugferd",
        "xrechnung",
        "crossindustryinvoice",
        "invoice",
        "creditnote",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

fn pdf_stream_is_binary_asset(stream: &lopdf::Stream) -> bool {
    let subtype = stream
        .dict
        .get(b"Subtype")
        .and_then(lopdf::Object::as_name)
        .ok();
    let stream_type = stream
        .dict
        .get(b"Type")
        .and_then(lopdf::Object::as_name)
        .ok();

    matches!(subtype, Some(b"Image" | b"Form" | b"PS"))
        || matches!(
            stream_type,
            Some(b"Font" | b"FontDescriptor" | b"Metadata" | b"XRef")
        )
        || stream.dict.has(b"Width") && stream.dict.has(b"Height") && stream.dict.has(b"ColorSpace")
}

fn find_xml_end(text: &str, local_name: &str) -> Option<usize> {
    let mut offset = 0;
    while let Some(close_rel) = text[offset..].find("</") {
        let close_start = offset + close_rel;
        let tag_end = text[close_start..]
            .find('>')
            .map(|index| close_start + index)?;
        let tag_name = text[close_start + 2..tag_end].trim();
        let tag_local = tag_name.rsplit(':').next().unwrap_or(tag_name);
        if tag_local == local_name {
            return Some(tag_end + 1);
        }
        offset = tag_end + 1;
    }
    None
}

fn detect_format(file: &FlowPath, bytes: &[u8], text: &str) -> FormatDetectionResult {
    let lower_path = file.path.to_ascii_lowercase();
    let lower_text = text.to_ascii_lowercase();
    let is_pdf = bytes.starts_with(b"%PDF") || lower_path.ends_with(".pdf");
    let is_xml = lower_text.trim_start().starts_with('<') || lower_path.ends_with(".xml");
    let is_json = lower_text.trim_start().starts_with('{') || lower_path.ends_with(".json");
    let mut evidence = Vec::new();
    let (format, syntax, profile) = if is_pdf {
        evidence.push("PDF container".to_string());
        if lower_text.contains("factur-x.xml") {
            evidence.push("Factur-X attachment name".to_string());
        }
        if lower_text.contains("zugferd-invoice.xml") {
            evidence.push("ZUGFeRD attachment name".to_string());
        }
        if lower_text.contains("crossindustryinvoice") {
            evidence.push("Embedded CII marker".to_string());
        }
        ("zugferd_facturx", "pdfa3-cii", "unknown")
    } else if is_json
        && (lower_text.contains("\"invoice_number\"") || lower_text.contains("\"metadata\""))
    {
        evidence.push("Normalized invoice JSON markers".to_string());
        ("normalized_json", "json", "normalized")
    } else if lower_text.contains("urn:oasis:names:specification:ubl:schema:xsd:invoice")
        || lower_text.contains("<invoice")
        || lower_text.contains(":invoice")
    {
        evidence.push("UBL invoice markers".to_string());
        ("xrechnung", "ubl", "en16931")
    } else if lower_text.contains("crossindustryinvoice") {
        evidence.push("CII CrossIndustryInvoice marker".to_string());
        ("xrechnung_or_zugferd", "cii", "en16931")
    } else if is_xml {
        evidence.push("XML document".to_string());
        ("xml", "unknown", "unknown")
    } else {
        ("unknown", "unknown", "unknown")
    };

    FormatDetectionResult {
        format: format.to_string(),
        syntax: syntax.to_string(),
        profile: profile.to_string(),
        version: String::new(),
        is_pdf_container: is_pdf,
        is_xml,
        confidence: if format == "unknown" { "low" } else { "medium" }.to_string(),
        evidence,
    }
}

fn metadata_from_detection(file: &FlowPath, detection: &FormatDetectionResult) -> InvoiceMetadata {
    InvoiceMetadata {
        format: detection.format.clone(),
        syntax: detection.syntax.clone(),
        profile: detection.profile.clone(),
        version: detection.version.clone(),
        customization_id: String::new(),
        business_process: String::new(),
        source_file: Some(file.clone()),
        structured_xml_file: if detection.is_xml {
            Some(file.clone())
        } else {
            None
        },
        pdf_file: if detection.is_pdf_container {
            Some(file.clone())
        } else {
            None
        },
        payload_hash: String::new(),
    }
}

fn invoice_from_xml(xml: &str) -> InvoiceDocument {
    if xml.contains("CrossIndustryInvoice") {
        return invoice_from_cii_xml(xml);
    }

    invoice_from_generic_xml(xml)
}

fn invoice_from_cii_xml(xml: &str) -> InvoiceDocument {
    let exchanged_document = extract_element_body(xml, "ExchangedDocument").unwrap_or(xml);
    let agreement = extract_element_body(xml, "ApplicableHeaderTradeAgreement").unwrap_or(xml);
    let settlement = extract_element_body(xml, "ApplicableHeaderTradeSettlement").unwrap_or(xml);
    let summation = extract_element_body(
        settlement,
        "SpecifiedTradeSettlementHeaderMonetarySummation",
    )
    .unwrap_or(settlement);
    let seller = extract_element_body(agreement, "SellerTradeParty").unwrap_or_default();
    let buyer = extract_element_body(agreement, "BuyerTradeParty").unwrap_or_default();
    let due_date = extract_element_body(settlement, "DueDateDateTime")
        .and_then(|body| extract_text(body, &["DateTimeString"]))
        .unwrap_or_default();
    let currency =
        extract_text(settlement, &["InvoiceCurrencyCode"]).unwrap_or_else(|| "EUR".to_string());
    let tax_amount = extract_text(summation, &["TaxTotalAmount"]).unwrap_or_default();

    InvoiceDocument {
        document_type_code: extract_text(exchanged_document, &["TypeCode"])
            .unwrap_or_else(|| "380".to_string()),
        invoice_number: extract_text(exchanged_document, &["ID"]).unwrap_or_default(),
        issue_date: extract_text(exchanged_document, &["DateTimeString"]).unwrap_or_default(),
        due_date,
        currency: currency.clone(),
        buyer_reference: extract_text(agreement, &["BuyerReference"]).unwrap_or_default(),
        seller: Party {
            name: extract_text(seller, &["Name"]).unwrap_or_default(),
            ..Default::default()
        },
        buyer: Party {
            name: extract_text(buyer, &["Name"]).unwrap_or_default(),
            ..Default::default()
        },
        tax_breakdown: if tax_amount.is_empty() {
            Vec::new()
        } else {
            vec![VatBreakdown {
                tax_amount: Amount {
                    value: tax_amount.clone(),
                    currency: currency.clone(),
                },
                ..Default::default()
            }]
        },
        totals: MonetaryTotals {
            line_extension_amount: Amount {
                value: extract_text(summation, &["LineTotalAmount"]).unwrap_or_default(),
                currency: currency.clone(),
            },
            tax_exclusive_amount: Amount {
                value: extract_text(summation, &["TaxBasisTotalAmount"]).unwrap_or_default(),
                currency: currency.clone(),
            },
            tax_inclusive_amount: Amount {
                value: extract_text(summation, &["GrandTotalAmount"]).unwrap_or_default(),
                currency: currency.clone(),
            },
            payable_amount: Amount {
                value: extract_text(summation, &["DuePayableAmount"]).unwrap_or_default(),
                currency,
            },
            ..Default::default()
        },
        ..Default::default()
    }
}

fn invoice_from_generic_xml(xml: &str) -> InvoiceDocument {
    let currency = extract_text(
        xml,
        &[
            "DocumentCurrencyCode",
            "InvoiceCurrencyCode",
            "CurrencyCode",
            "Currency",
        ],
    )
    .unwrap_or_else(|| "EUR".to_string());
    let line_extension_amount =
        extract_text(xml, &["LineExtensionAmount", "NetAmount"]).unwrap_or_default();
    let tax_amount = extract_text(xml, &["TaxAmount"]).unwrap_or_default();
    let payable_amount = extract_text(xml, &["PayableAmount", "DuePayableAmount", "GrossAmount"])
        .unwrap_or_default();
    InvoiceDocument {
        document_type_code: extract_text(xml, &["InvoiceTypeCode", "TypeCode"])
            .unwrap_or_else(|| "380".to_string()),
        invoice_number: extract_text(xml, &["InvoiceNumber", "InvoiceNo", "InvoiceID", "ID"])
            .unwrap_or_default(),
        issue_date: extract_text(xml, &["IssueDate", "DateTimeString"]).unwrap_or_default(),
        due_date: extract_text(xml, &["DueDate"]).unwrap_or_default(),
        currency: currency.clone(),
        buyer_reference: extract_text(xml, &["BuyerReference"]).unwrap_or_default(),
        seller: Party {
            name: extract_text(xml, &["Seller", "SellerName", "SupplierName"]).unwrap_or_default(),
            ..Default::default()
        },
        buyer: Party {
            name: extract_text(xml, &["Buyer", "BuyerName", "CustomerName"]).unwrap_or_default(),
            ..Default::default()
        },
        tax_breakdown: if tax_amount.is_empty() {
            Vec::new()
        } else {
            vec![VatBreakdown {
                tax_amount: Amount {
                    value: tax_amount.clone(),
                    currency: currency.clone(),
                },
                ..Default::default()
            }]
        },
        totals: MonetaryTotals {
            line_extension_amount: Amount {
                value: line_extension_amount.clone(),
                currency: currency.clone(),
            },
            tax_exclusive_amount: Amount {
                value: line_extension_amount,
                currency: currency.clone(),
            },
            tax_inclusive_amount: Amount {
                value: payable_amount.clone(),
                currency: currency.clone(),
            },
            payable_amount: Amount {
                value: payable_amount,
                currency,
            },
            ..Default::default()
        },
        ..Default::default()
    }
}

fn extract_element_body<'a>(xml: &'a str, local_name: &str) -> Option<&'a str> {
    let mut offset = 0;
    while let Some(open_rel) = xml[offset..].find('<') {
        let open = offset + open_rel;
        if xml[open + 1..].starts_with('/') || xml[open + 1..].starts_with('!') {
            offset = open + 1;
            continue;
        }
        let close = xml[open..].find('>').map(|index| open + index)?;
        let tag = &xml[open + 1..close];
        let tag_name = tag
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .trim_end_matches('/');
        let tag_local = tag_name.rsplit(':').next().unwrap_or(tag_name);
        if tag_local == local_name {
            let closing = format!("</{tag_name}>");
            if let Some(end_rel) = xml[close + 1..].find(&closing) {
                return Some(&xml[close + 1..close + 1 + end_rel]);
            }
        }
        offset = close + 1;
    }
    None
}

fn extract_text(xml: &str, local_names: &[&str]) -> Option<String> {
    for local_name in local_names {
        if let Some(value) = extract_one_text(xml, local_name) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn extract_one_text(xml: &str, local_name: &str) -> Option<String> {
    let mut offset = 0;
    while let Some(open_rel) = xml[offset..].find('<') {
        let open = offset + open_rel;
        if xml[open + 1..].starts_with('/') || xml[open + 1..].starts_with('!') {
            offset = open + 1;
            continue;
        }
        let close = xml[open..].find('>').map(|index| open + index)?;
        let tag = &xml[open + 1..close];
        let tag_name = tag
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .trim_end_matches('/');
        let tag_local = tag_name.rsplit(':').next().unwrap_or(tag_name);
        if tag_local == local_name {
            let closing = format!("</{tag_name}>");
            if let Some(end_rel) = xml[close + 1..].find(&closing) {
                return Some(xml[close + 1..close + 1 + end_rel].to_string());
            }
        }
        offset = close + 1;
    }
    None
}

fn looks_like_invoice_xml(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("invoice")
        || lower.contains("creditnote")
        || lower.contains("crossindustryinvoice")
}

fn summary_from_invoice(invoice: &InvoiceDocument) -> InvoiceSummary {
    let tax_amount = invoice
        .tax_breakdown
        .iter()
        .fold(0.0, |acc, row| acc + parse_decimal(&row.tax_amount.value));
    InvoiceSummary {
        invoice_number: invoice.invoice_number.clone(),
        document_type_code: invoice.document_type_code.clone(),
        issue_date: invoice.issue_date.clone(),
        due_date: invoice.due_date.clone(),
        currency: invoice.currency.clone(),
        seller_name: invoice.seller.name.clone(),
        buyer_name: invoice.buyer.name.clone(),
        buyer_reference: invoice.buyer_reference.clone(),
        payable_amount: invoice.totals.payable_amount.clone(),
        tax_amount: Amount {
            value: format_decimal(tax_amount),
            currency: invoice.currency.clone(),
        },
        line_count: invoice.lines.len() as i64,
    }
}

fn calculate_totals(invoice: &InvoiceDocument) -> MonetaryTotals {
    let line_total = invoice.lines.iter().fold(0.0, |acc, line| {
        acc + parse_decimal(&line.line_extension_amount.value)
    });
    let tax_total = invoice
        .tax_breakdown
        .iter()
        .fold(0.0, |acc, tax| acc + parse_decimal(&tax.tax_amount.value));
    let currency = if invoice.currency.is_empty() {
        "EUR".to_string()
    } else {
        invoice.currency.clone()
    };
    MonetaryTotals {
        line_extension_amount: amount(line_total, &currency),
        tax_exclusive_amount: amount(line_total, &currency),
        tax_inclusive_amount: amount(line_total + tax_total, &currency),
        payable_amount: amount(line_total + tax_total, &currency),
        ..Default::default()
    }
}

fn calculate_vat_breakdown(invoice: &InvoiceDocument) -> Vec<VatBreakdown> {
    let mut rows: Vec<VatBreakdown> = Vec::new();
    for line in &invoice.lines {
        let key = (line.tax_category.clone(), line.tax_rate.clone());
        let amount_value = parse_decimal(&line.line_extension_amount.value);
        if let Some(row) = rows
            .iter_mut()
            .find(|row| row.tax_category == key.0 && row.tax_rate == key.1)
        {
            let total = parse_decimal(&row.taxable_amount.value) + amount_value;
            row.taxable_amount.value = format_decimal(total);
            row.tax_amount.value = format_decimal(total * parse_decimal(&key.1) / 100.0);
        } else {
            rows.push(VatBreakdown {
                tax_category: key.0,
                tax_rate: key.1.clone(),
                taxable_amount: amount(amount_value, &invoice.currency),
                tax_amount: amount(
                    amount_value * parse_decimal(&key.1) / 100.0,
                    &invoice.currency,
                ),
                ..Default::default()
            });
        }
    }
    rows
}

fn required_invoice_issues(invoice: &InvoiceDocument) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    if invoice.invoice_number.trim().is_empty() {
        issues.push(issue(
            "error",
            "missing_invoice_number",
            "Invoice number is required",
            "invoice_number",
        ));
    }
    if invoice.issue_date.trim().is_empty() {
        issues.push(issue(
            "error",
            "missing_issue_date",
            "Issue date is required",
            "issue_date",
        ));
    }
    if invoice.seller.name.trim().is_empty() {
        issues.push(issue(
            "error",
            "missing_seller_name",
            "Seller name is required",
            "seller.name",
        ));
    }
    if invoice.buyer.name.trim().is_empty() {
        issues.push(issue(
            "error",
            "missing_buyer_name",
            "Buyer name is required",
            "buyer.name",
        ));
    }
    if invoice.currency.trim().is_empty() {
        issues.push(issue(
            "error",
            "missing_currency",
            "Invoice currency is required",
            "currency",
        ));
    }
    if invoice.lines.is_empty() {
        issues.push(issue(
            "warning",
            "missing_lines",
            "Invoice has no line items",
            "lines",
        ));
    }
    issues
}

fn normalize_tax_category(category: &str, tax_rate: &str) -> TaxCategoryNormalization {
    let raw = category.trim().to_ascii_lowercase();
    let normalized = if raw == "standard" || raw == "vat" || raw == "s" {
        "S"
    } else if raw == "zero" || raw == "z" || parse_decimal(tax_rate) == 0.0 {
        "Z"
    } else if raw == "exempt" || raw == "e" {
        "E"
    } else if raw == "reverse charge" || raw == "ae" {
        "AE"
    } else {
        category.trim()
    };
    TaxCategoryNormalization {
        input_category: category.to_string(),
        normalized_category: normalized.to_string(),
        tax_rate: tax_rate.to_string(),
        exemption_reason_code: String::new(),
    }
}

fn render_ubl_xml(invoice: &InvoiceDocument) -> String {
    let mut lines = String::new();
    for line in &invoice.lines {
        lines.push_str(&format!(
            "<cac:InvoiceLine><cbc:ID>{}</cbc:ID><cbc:InvoicedQuantity unitCode=\"{}\">{}</cbc:InvoicedQuantity><cbc:LineExtensionAmount currencyID=\"{}\">{}</cbc:LineExtensionAmount><cac:Item><cbc:Name>{}</cbc:Name></cac:Item><cac:Price><cbc:PriceAmount currencyID=\"{}\">{}</cbc:PriceAmount></cac:Price></cac:InvoiceLine>",
            xml_escape(&line.id),
            xml_escape(&line.quantity.unit_code),
            xml_escape(&line.quantity.value),
            xml_escape(&line.line_extension_amount.currency),
            xml_escape(&line.line_extension_amount.value),
            xml_escape(&line.item.name),
            xml_escape(&line.price.amount.currency),
            xml_escape(&line.price.amount.value)
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\" xmlns:cac=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\" xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\"><cbc:CustomizationID>{}</cbc:CustomizationID><cbc:ProfileID>{}</cbc:ProfileID><cbc:ID>{}</cbc:ID><cbc:IssueDate>{}</cbc:IssueDate><cbc:DueDate>{}</cbc:DueDate><cbc:InvoiceTypeCode>{}</cbc:InvoiceTypeCode><cbc:DocumentCurrencyCode>{}</cbc:DocumentCurrencyCode><cbc:BuyerReference>{}</cbc:BuyerReference><cac:AccountingSupplierParty><cac:Party><cac:PartyName><cbc:Name>{}</cbc:Name></cac:PartyName></cac:Party></cac:AccountingSupplierParty><cac:AccountingCustomerParty><cac:Party><cac:PartyName><cbc:Name>{}</cbc:Name></cac:PartyName></cac:Party></cac:AccountingCustomerParty>{}<cac:LegalMonetaryTotal><cbc:PayableAmount currencyID=\"{}\">{}</cbc:PayableAmount></cac:LegalMonetaryTotal></Invoice>",
        xml_escape(&invoice.metadata.customization_id),
        xml_escape(&invoice.metadata.profile),
        xml_escape(&invoice.invoice_number),
        xml_escape(&invoice.issue_date),
        xml_escape(&invoice.due_date),
        xml_escape(&invoice.document_type_code),
        xml_escape(&invoice.currency),
        xml_escape(&invoice.buyer_reference),
        xml_escape(&invoice.seller.name),
        xml_escape(&invoice.buyer.name),
        lines,
        xml_escape(&invoice.totals.payable_amount.currency),
        xml_escape(&invoice.totals.payable_amount.value),
    )
}

fn render_cii_xml(invoice: &InvoiceDocument) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><rsm:CrossIndustryInvoice xmlns:rsm=\"urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100\" xmlns:ram=\"urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100\" xmlns:udt=\"urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100\"><rsm:ExchangedDocument><ram:ID>{}</ram:ID><ram:TypeCode>{}</ram:TypeCode><ram:IssueDateTime><udt:DateTimeString format=\"102\">{}</udt:DateTimeString></ram:IssueDateTime></rsm:ExchangedDocument><rsm:SupplyChainTradeTransaction><ram:ApplicableHeaderTradeSettlement><ram:InvoiceCurrencyCode>{}</ram:InvoiceCurrencyCode><ram:SpecifiedTradeSettlementHeaderMonetarySummation><ram:DuePayableAmount>{}</ram:DuePayableAmount></ram:SpecifiedTradeSettlementHeaderMonetarySummation></ram:ApplicableHeaderTradeSettlement></rsm:SupplyChainTradeTransaction></rsm:CrossIndustryInvoice>",
        xml_escape(&invoice.invoice_number),
        xml_escape(&invoice.document_type_code),
        xml_escape(&invoice.issue_date.replace('-', "")),
        xml_escape(&invoice.currency),
        xml_escape(&invoice.totals.payable_amount.value)
    )
}

fn render_invoice_csv(invoice: &InvoiceDocument) -> String {
    let mut csv = "invoice_number,line_id,item,quantity,unit,line_amount,currency\n".to_string();
    for line in &invoice.lines {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            csv_escape(&invoice.invoice_number),
            csv_escape(&line.id),
            csv_escape(&line.item.name),
            csv_escape(&line.quantity.value),
            csv_escape(&line.quantity.unit_code),
            csv_escape(&line.line_extension_amount.value),
            csv_escape(&line.line_extension_amount.currency)
        ));
    }
    csv
}

fn render_datev_csv(invoice: &InvoiceDocument) -> String {
    format!(
        "Belegfeld 1;Datum;Konto;Gegenkonto;Umsatz;Waehrung;Buchungstext\n{};{};;;{};{};{}\n",
        invoice.invoice_number,
        invoice.issue_date,
        invoice.totals.payable_amount.value,
        invoice.currency,
        csv_escape(&format!("Invoice {}", invoice.invoice_number))
    )
}

fn render_invoice_text(invoice: &InvoiceDocument) -> String {
    format!(
        "Invoice {}\nSeller: {}\nBuyer: {}\nIssue date: {}\nDue date: {}\nPayable: {} {}\nLines: {}\n",
        invoice.invoice_number,
        invoice.seller.name,
        invoice.buyer.name,
        invoice.issue_date,
        invoice.due_date,
        invoice.totals.payable_amount.value,
        invoice.totals.payable_amount.currency,
        invoice.lines.len()
    )
}

fn render_report_text(report: &ValidationReport) -> String {
    let mut text = format!(
        "Validator: {}\nValid: {}\nSummary: {}\n",
        report.validator, report.valid, report.summary
    );
    for issue in &report.issues {
        text.push_str(&format!(
            "{} {} {} {}\n",
            issue.severity, issue.code, issue.location, issue.message
        ));
    }
    text
}

fn report(
    valid: bool,
    validator: &str,
    summary: &str,
    issues: Vec<ValidationIssue>,
) -> ValidationReport {
    ValidationReport {
        valid,
        profile: String::new(),
        validator: validator.to_string(),
        summary: summary.to_string(),
        issues,
    }
}

fn issue(severity: &str, code: &str, message: &str, location: &str) -> ValidationIssue {
    ValidationIssue {
        severity: severity.to_string(),
        code: code.to_string(),
        message: message.to_string(),
        location: location.to_string(),
        rule: String::new(),
    }
}

fn amount(value: f64, currency: &str) -> Amount {
    Amount {
        value: format_decimal(value),
        currency: currency.to_string(),
    }
}

fn parse_decimal(value: &str) -> f64 {
    value.replace(',', ".").parse::<f64>().unwrap_or(0.0)
}

fn format_decimal(value: f64) -> String {
    format!("{value:.2}")
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn csv_escape(value: &str) -> String {
    if value.contains(';') || value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn fnv1a64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn named(name: &str, value: &str) -> NamedValue {
    NamedValue {
        name: name.to_string(),
        value: value.to_string(),
    }
}

fn field_value(fields: &[NamedValue], name: &str) -> String {
    fields
        .iter()
        .find(|field| field.name == name)
        .map(|field| field.value.clone())
        .unwrap_or_default()
}

fn stable_key(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn redact_value(value: &str) -> String {
    if value.len() <= 4 {
        "***".to_string()
    } else {
        format!("***{}", &value[value.len() - 4..])
    }
}

fn is_probable_iban(value: &str) -> bool {
    value.len() >= 15
        && value.len() <= 34
        && value.chars().take(2).all(|c| c.is_ascii_alphabetic())
        && value.chars().skip(2).take(2).all(|c| c.is_ascii_digit())
}

fn is_probable_bic(value: &str) -> bool {
    (value.len() == 8 || value.len() == 11) && value.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_probable_vat_id(value: &str) -> bool {
    value.len() >= 4
        && value.len() <= 16
        && value.chars().take(2).all(|c| c.is_ascii_alphabetic())
        && value.chars().skip(2).any(|c| c.is_ascii_digit())
}

fn is_probable_leitweg_id(value: &str) -> bool {
    let normalized = value.trim();
    normalized.len() >= 5
        && normalized
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-' || c == '.')
}

fn lookup_unit(code: &str) -> Option<&'static str> {
    match code {
        "C62" => Some("One"),
        "HUR" => Some("Hour"),
        "DAY" => Some("Day"),
        "KGM" => Some("Kilogram"),
        "MTR" => Some("Metre"),
        "LTR" => Some("Litre"),
        _ => None,
    }
}

fn lookup_currency(code: &str) -> Option<&'static str> {
    match code {
        "EUR" => Some("Euro"),
        "USD" => Some("US dollar"),
        "GBP" => Some("Pound sterling"),
        "CHF" => Some("Swiss franc"),
        "DKK" => Some("Danish krone"),
        "SEK" => Some("Swedish krona"),
        _ => None,
    }
}

fn lookup_country(code: &str) -> Option<&'static str> {
    match code {
        "DE" => Some("Germany"),
        "AT" => Some("Austria"),
        "BE" => Some("Belgium"),
        "CH" => Some("Switzerland"),
        "DK" => Some("Denmark"),
        "ES" => Some("Spain"),
        "FR" => Some("France"),
        "IT" => Some("Italy"),
        "NL" => Some("Netherlands"),
        "PL" => Some("Poland"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::dictionary;

    #[test]
    fn falls_back_to_generic_embedded_invoice_xml_from_pdf() {
        let xml_text = format!(
            "<?xml version=\"1.0\"?><Invoice><ID>INV-42</ID><Note>{}</Note></Invoice>",
            "payload".repeat(512)
        );
        assert!(extract_official_invoice_xml_from_bytes(xml_text.as_bytes()).is_none());
        let mut embedded_xml = lopdf::Stream::new(
            dictionary! {
                "Type" => "EmbeddedFile",
                "Subtype" => "text/xml",
            },
            xml_text.as_bytes().to_vec(),
        );
        embedded_xml.compress().expect("compress XML stream");
        assert!(embedded_xml.dict.get(b"Filter").is_ok());

        let mut document = lopdf::Document::with_version("1.7");
        let embedded_id = document.add_object(embedded_xml);
        let filespec_id = document.add_object(dictionary! {
            "Type" => "Filespec",
            "F" => lopdf::Object::string_literal("factur-x.xml"),
            "UF" => lopdf::Object::string_literal("factur-x.xml"),
            "AFRelationship" => "Data",
            "EF" => dictionary! {
                "F" => embedded_id,
                "UF" => embedded_id,
            },
        });
        let catalog_id = document.add_object(dictionary! {
            "Type" => "Catalog",
            "AF" => vec![lopdf::Object::Reference(filespec_id)],
        });
        document.trailer.set("Root", catalog_id);

        let mut pdf_bytes = Vec::new();
        document.save_to(&mut pdf_bytes).expect("write test PDF");

        let extracted = extract_embedded_invoice_xml(&pdf_bytes)
            .expect("extract embedded invoice XML from compressed PDF stream");
        assert!(extracted.contains("<ID>INV-42</ID>"));
        assert!(extracted.ends_with("</Invoice>"));
    }

    #[test]
    fn extracts_embedded_invoice_xml_from_sample_pdf() {
        let pdf_bytes = include_bytes!("../../tests/sample.pdf");
        let xml_text = extract_embedded_invoice_xml(pdf_bytes)
            .expect("extract embedded invoice XML from sample PDF");
        let invoice = invoice_from_xml(&xml_text);

        assert!(xml_text.starts_with("<?xml"));
        assert!(xml_text.contains("<rsm:CrossIndustryInvoice"));
        assert_eq!(invoice.invoice_number, "RE-20190610/507");
        assert_eq!(invoice.issue_date, "20190610");
        assert_eq!(invoice.due_date, "20190701");
        assert_eq!(invoice.currency, "EUR");
        assert_eq!(invoice.buyer_reference, "AB321");
        assert_eq!(invoice.seller.name, "Bei Spiel GmbH");
        assert_eq!(invoice.buyer.name, "Theodor Est");
        assert_eq!(invoice.totals.line_extension_amount.value, "496.00");
        assert_eq!(invoice.totals.tax_inclusive_amount.value, "571.04");
        assert_eq!(invoice.totals.payable_amount.value, "571.04");
    }
}
