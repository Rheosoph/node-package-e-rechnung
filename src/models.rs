use flow_like_wasm_sdk::{schemars, FlowPath, JsonSchema};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Amount {
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub currency: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Quantity {
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub unit_code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ElectronicAddress {
    #[serde(default)]
    pub scheme_id: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct TaxRegistration {
    #[serde(default)]
    pub scheme_id: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Address {
    #[serde(default)]
    pub street: String,
    #[serde(default)]
    pub additional_street: String,
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub postal_code: String,
    #[serde(default)]
    pub country_subdivision: String,
    #[serde(default)]
    pub country_code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Contact {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Party {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub trading_name: String,
    #[serde(default)]
    pub legal_registration_id: String,
    #[serde(default)]
    pub endpoint: Option<ElectronicAddress>,
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub contact: Contact,
    #[serde(default)]
    pub tax_registrations: Vec<TaxRegistration>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceReference {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub issue_date: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PaymentAccount {
    #[serde(default)]
    pub iban: String,
    #[serde(default)]
    pub bic: String,
    #[serde(default)]
    pub account_name: String,
    #[serde(default)]
    pub bank_name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PaymentTerms {
    #[serde(default)]
    pub due_date: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub discount_terms: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PaymentInfo {
    #[serde(default)]
    pub payment_means_code: String,
    #[serde(default)]
    pub payment_id: String,
    #[serde(default)]
    pub account: Option<PaymentAccount>,
    #[serde(default)]
    pub terms: PaymentTerms,
    #[serde(default)]
    pub sepa_mandate_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct AllowanceCharge {
    #[serde(default)]
    pub is_charge: bool,
    #[serde(default)]
    pub reason_code: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub amount: Amount,
    #[serde(default)]
    pub base_amount: Amount,
    #[serde(default)]
    pub percentage: String,
    #[serde(default)]
    pub tax_category: String,
    #[serde(default)]
    pub tax_rate: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Item {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub seller_item_id: String,
    #[serde(default)]
    pub buyer_item_id: String,
    #[serde(default)]
    pub standard_item_id: String,
    #[serde(default)]
    pub standard_item_scheme: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Price {
    #[serde(default)]
    pub amount: Amount,
    #[serde(default)]
    pub base_quantity: Quantity,
    #[serde(default)]
    pub allowance: Option<AllowanceCharge>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceLine {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub quantity: Quantity,
    #[serde(default)]
    pub line_extension_amount: Amount,
    #[serde(default)]
    pub item: Item,
    #[serde(default)]
    pub price: Price,
    #[serde(default)]
    pub tax_category: String,
    #[serde(default)]
    pub tax_rate: String,
    #[serde(default)]
    pub allowances_charges: Vec<AllowanceCharge>,
    #[serde(default)]
    pub references: Vec<InvoiceReference>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct VatBreakdown {
    #[serde(default)]
    pub tax_category: String,
    #[serde(default)]
    pub tax_rate: String,
    #[serde(default)]
    pub taxable_amount: Amount,
    #[serde(default)]
    pub tax_amount: Amount,
    #[serde(default)]
    pub exemption_reason_code: String,
    #[serde(default)]
    pub exemption_reason: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct MonetaryTotals {
    #[serde(default)]
    pub line_extension_amount: Amount,
    #[serde(default)]
    pub tax_exclusive_amount: Amount,
    #[serde(default)]
    pub tax_inclusive_amount: Amount,
    #[serde(default)]
    pub allowance_total_amount: Amount,
    #[serde(default)]
    pub charge_total_amount: Amount,
    #[serde(default)]
    pub prepaid_amount: Amount,
    #[serde(default)]
    pub payable_rounding_amount: Amount,
    #[serde(default)]
    pub payable_amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceAttachment {
    #[serde(default)]
    pub file: Option<FlowPath>,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub mime_type: String,
    #[serde(default)]
    pub relationship: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub embedded_object_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceMetadata {
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub syntax: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub customization_id: String,
    #[serde(default)]
    pub business_process: String,
    #[serde(default)]
    pub source_file: Option<FlowPath>,
    #[serde(default)]
    pub structured_xml_file: Option<FlowPath>,
    #[serde(default)]
    pub pdf_file: Option<FlowPath>,
    #[serde(default)]
    pub payload_hash: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceDocument {
    #[serde(default)]
    pub metadata: InvoiceMetadata,
    #[serde(default)]
    pub document_type_code: String,
    #[serde(default)]
    pub invoice_number: String,
    #[serde(default)]
    pub issue_date: String,
    #[serde(default)]
    pub due_date: String,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub buyer_reference: String,
    #[serde(default)]
    pub seller: Party,
    #[serde(default)]
    pub buyer: Party,
    #[serde(default)]
    pub payee: Option<Party>,
    #[serde(default)]
    pub tax_representative: Option<Party>,
    #[serde(default)]
    pub payment: PaymentInfo,
    #[serde(default)]
    pub references: Vec<InvoiceReference>,
    #[serde(default)]
    pub lines: Vec<InvoiceLine>,
    #[serde(default)]
    pub document_allowances_charges: Vec<AllowanceCharge>,
    #[serde(default)]
    pub tax_breakdown: Vec<VatBreakdown>,
    #[serde(default)]
    pub totals: MonetaryTotals,
    #[serde(default)]
    pub attachments: Vec<InvoiceAttachment>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RawInvoiceDocument {
    #[serde(default)]
    pub source_file: Option<FlowPath>,
    #[serde(default)]
    pub structured_xml_file: Option<FlowPath>,
    #[serde(default)]
    pub pdf_file: Option<FlowPath>,
    #[serde(default)]
    pub xml_text: String,
    #[serde(default)]
    pub size_bytes: i64,
    #[serde(default)]
    pub metadata: InvoiceMetadata,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct FormatDetectionResult {
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub syntax: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub is_pdf_container: bool,
    #[serde(default)]
    pub is_xml: bool,
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ReadInvoiceOptions {
    #[serde(default)]
    pub parse_embedded_xml: bool,
    #[serde(default)]
    pub strict_utf8: bool,
    #[serde(default)]
    pub keep_xml_text: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct BatchReadOptions {
    #[serde(default)]
    pub recursive: bool,
    #[serde(default)]
    pub include_pdf: bool,
    #[serde(default)]
    pub include_xml: bool,
    #[serde(default)]
    pub fail_fast: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct FileWriteOptions {
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub overwrite: bool,
    #[serde(default)]
    pub pretty_print: bool,
    #[serde(default)]
    pub validate_before_write: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct FormatWriteOptions {
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub syntax: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub include_attachments: bool,
    #[serde(default)]
    pub validate_before_write: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct WriteInvoiceResult {
    #[serde(default)]
    pub output_file: Option<FlowPath>,
    #[serde(default)]
    pub structured_xml_file: Option<FlowPath>,
    #[serde(default)]
    pub pdf_file: Option<FlowPath>,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValidationIssue {
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub rule: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValidationReport {
    #[serde(default)]
    pub valid: bool,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub validator: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub issues: Vec<ValidationIssue>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceSummary {
    #[serde(default)]
    pub invoice_number: String,
    #[serde(default)]
    pub document_type_code: String,
    #[serde(default)]
    pub issue_date: String,
    #[serde(default)]
    pub due_date: String,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub seller_name: String,
    #[serde(default)]
    pub buyer_name: String,
    #[serde(default)]
    pub buyer_reference: String,
    #[serde(default)]
    pub payable_amount: Amount,
    #[serde(default)]
    pub tax_amount: Amount,
    #[serde(default)]
    pub line_count: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct AttachmentExtractionResult {
    #[serde(default)]
    pub source_file: Option<FlowPath>,
    #[serde(default)]
    pub output_directory: Option<FlowPath>,
    #[serde(default)]
    pub attachments: Vec<InvoiceAttachment>,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RenderOptions {
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub include_validation: bool,
    #[serde(default)]
    pub include_line_details: bool,
    #[serde(default)]
    pub output_format: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RenderedPreview {
    #[serde(default)]
    pub output_file: Option<FlowPath>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PaymentSummary {
    #[serde(default)]
    pub payee_name: String,
    #[serde(default)]
    pub iban: String,
    #[serde(default)]
    pub bic: String,
    #[serde(default)]
    pub payment_reference: String,
    #[serde(default)]
    pub due_date: String,
    #[serde(default)]
    pub amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct BookingProposal {
    #[serde(default)]
    pub supplier_name: String,
    #[serde(default)]
    pub invoice_number: String,
    #[serde(default)]
    pub booking_text: String,
    #[serde(default)]
    pub cost_center: String,
    #[serde(default)]
    pub general_ledger_account: String,
    #[serde(default)]
    pub amount: Amount,
    #[serde(default)]
    pub tax_breakdown: Vec<VatBreakdown>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ApprovalFields {
    #[serde(default)]
    pub supplier_name: String,
    #[serde(default)]
    pub invoice_number: String,
    #[serde(default)]
    pub buyer_reference: String,
    #[serde(default)]
    pub due_date: String,
    #[serde(default)]
    pub payable_amount: Amount,
    #[serde(default)]
    pub iban: String,
    #[serde(default)]
    pub validation_status: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct Anomaly {
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct AnomalyReport {
    #[serde(default)]
    pub has_anomalies: bool,
    #[serde(default)]
    pub anomalies: Vec<Anomaly>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct IdentifierValidationRequest {
    #[serde(default)]
    pub identifier: String,
    #[serde(default)]
    pub scheme: String,
    #[serde(default)]
    pub country_code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct IdentifierValidationResult {
    #[serde(default)]
    pub valid: bool,
    #[serde(default)]
    pub normalized: String,
    #[serde(default)]
    pub scheme: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct CodeLookupRequest {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub list: String,
    #[serde(default)]
    pub locale: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct LookupResult {
    #[serde(default)]
    pub found: bool,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub list: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct TaxCategoryNormalization {
    #[serde(default)]
    pub input_category: String,
    #[serde(default)]
    pub normalized_category: String,
    #[serde(default)]
    pub tax_rate: String,
    #[serde(default)]
    pub exemption_reason_code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PaymentMeansMapping {
    #[serde(default)]
    pub input_method: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceNumberRequest {
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub sequence: i64,
    #[serde(default)]
    pub issue_date: String,
    #[serde(default)]
    pub pad_width: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct InvoiceNumberResult {
    #[serde(default)]
    pub invoice_number: String,
    #[serde(default)]
    pub sequence: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PayloadHashResult {
    #[serde(default)]
    pub algorithm: String,
    #[serde(default)]
    pub hash: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct CompareInvoiceResult {
    #[serde(default)]
    pub comparable: bool,
    #[serde(default)]
    pub differences: Vec<String>,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ConversionOptions {
    #[serde(default)]
    pub source_syntax: String,
    #[serde(default)]
    pub target_syntax: String,
    #[serde(default)]
    pub preserve_extensions: bool,
    #[serde(default)]
    pub target_profile: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ExportOptions {
    #[serde(default)]
    pub delimiter: String,
    #[serde(default)]
    pub include_header: bool,
    #[serde(default)]
    pub date_format: String,
    #[serde(default)]
    pub decimal_separator: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct NamedValue {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ErpInvoicePayload {
    #[serde(default)]
    pub system: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub fields: Vec<NamedValue>,
    #[serde(default)]
    pub invoice: Option<InvoiceDocument>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct MasterDataMapping {
    #[serde(default)]
    pub party: Party,
    #[serde(default)]
    pub external_id: String,
    #[serde(default)]
    pub mapping_confidence: String,
    #[serde(default)]
    pub fields: Vec<NamedValue>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct BookingAccountAssignment {
    #[serde(default)]
    pub line_id: String,
    #[serde(default)]
    pub cost_center: String,
    #[serde(default)]
    pub general_ledger_account: String,
    #[serde(default)]
    pub tax_code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct MatchRequest {
    #[serde(default)]
    pub invoice: InvoiceDocument,
    #[serde(default)]
    pub reference_file: Option<FlowPath>,
    #[serde(default)]
    pub reference_id: String,
    #[serde(default)]
    pub tolerance_amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct MatchResult {
    #[serde(default)]
    pub matched: bool,
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub matched_reference_id: String,
    #[serde(default)]
    pub differences: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct TransportEnvelope {
    #[serde(default)]
    pub invoice_file: Option<FlowPath>,
    #[serde(default)]
    pub invoice: Option<InvoiceDocument>,
    #[serde(default)]
    pub sender_id: String,
    #[serde(default)]
    pub receiver_id: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct TransportResult {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub message_id: String,
    #[serde(default)]
    pub received_files: Vec<FlowPath>,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct EmailFetchRequest {
    #[serde(default)]
    pub mailbox: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub since: String,
    #[serde(default)]
    pub output_directory: Option<FlowPath>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortalSubmissionRequest {
    #[serde(default)]
    pub endpoint_url: String,
    #[serde(default)]
    pub invoice_file: Option<FlowPath>,
    #[serde(default)]
    pub credentials_profile: String,
    #[serde(default)]
    pub fields: Vec<NamedValue>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortalSubmissionResult {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub submission_id: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ArchiveOptions {
    #[serde(default)]
    pub archive_subdirectory: String,
    #[serde(default)]
    pub preserve_original_filename: bool,
    #[serde(default)]
    pub write_metadata: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ArchiveResult {
    #[serde(default)]
    pub archived_file: Option<FlowPath>,
    #[serde(default)]
    pub metadata_file: Option<FlowPath>,
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct AuditBundle {
    #[serde(default)]
    pub original_file: Option<FlowPath>,
    #[serde(default)]
    pub structured_xml_file: Option<FlowPath>,
    #[serde(default)]
    pub normalized_json_file: Option<FlowPath>,
    #[serde(default)]
    pub validation_report_file: Option<FlowPath>,
    #[serde(default)]
    pub manifest_file: Option<FlowPath>,
    #[serde(default)]
    pub payload_hash: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct DuplicateCheckRequest {
    #[serde(default)]
    pub invoice: InvoiceDocument,
    #[serde(default)]
    pub index_file: Option<FlowPath>,
    #[serde(default)]
    pub supplier_key: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct DuplicateCheckResult {
    #[serde(default)]
    pub duplicate: bool,
    #[serde(default)]
    pub duplicate_key: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RetentionMetadata {
    #[serde(default)]
    pub document_id: String,
    #[serde(default)]
    pub retention_start_date: String,
    #[serde(default)]
    pub retention_end_date: String,
    #[serde(default)]
    pub jurisdiction: String,
    #[serde(default)]
    pub legal_basis: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RedactionOptions {
    #[serde(default)]
    pub redact_bank_account: bool,
    #[serde(default)]
    pub redact_contact_data: bool,
    #[serde(default)]
    pub redact_tax_ids: bool,
    #[serde(default)]
    pub keep_invoice_totals: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SignatureOptions {
    #[serde(default)]
    pub algorithm: String,
    #[serde(default)]
    pub key_id: String,
    #[serde(default)]
    pub include_timestamp: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct HashManifest {
    #[serde(default)]
    pub algorithm: String,
    #[serde(default)]
    pub entries: Vec<NamedValue>,
    #[serde(default)]
    pub manifest_file: Option<FlowPath>,
    #[serde(default)]
    pub signature: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct HashCheckResult {
    #[serde(default)]
    pub valid: bool,
    #[serde(default)]
    pub checked_entries: i64,
    #[serde(default)]
    pub differences: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct XmlValidationOptions {
    #[serde(default)]
    pub require_known_invoice_root: bool,
    #[serde(default)]
    pub require_namespace: bool,
    #[serde(default)]
    pub max_size_bytes: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RuleValidationOptions {
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub rule_set_version: String,
    #[serde(default)]
    pub include_warnings: bool,
    #[serde(default)]
    pub strict: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct GermanB2BValidationResult {
    #[serde(default)]
    pub accepted_for_receiving: bool,
    #[serde(default)]
    pub outbound_obligation_period: String,
    #[serde(default)]
    pub report: ValidationReport,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct B2GValidationResult {
    #[serde(default)]
    pub has_buyer_reference: bool,
    #[serde(default)]
    pub has_leitweg_id: bool,
    #[serde(default)]
    pub report: ValidationReport,
}
