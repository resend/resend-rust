use std::fmt;
use std::sync::Arc;

use reqwest::Method;
use types::DeleteDomainResponse;

use crate::{Config, Result, domains::types::VerifyDomainResponse};
use crate::{
    list_opts::{ListOptions, ListResponse},
    types::{
        CreateDomainClaimOptions, CreateDomainOptions, Domain, DomainChanges, DomainClaim,
        EnableForgeOptions, GetDomainConnectLinkResponse, VerifyDomainOptions,
    },
};

use self::types::UpdateDomainResponse;

/// `Resend` APIs for `/domains` endpoints.
#[derive(Clone)]
pub struct DomainsSvc(pub(crate) Arc<Config>);

impl DomainsSvc {
    /// Creates a domain through the Resend Email API.
    ///
    /// <https://resend.com/docs/api-reference/domains/create-domain>
    #[maybe_async::maybe_async]
    pub async fn create(&self, domain: CreateDomainOptions) -> Result<Domain> {
        let request = self.0.build(Method::POST, "/domains");
        let response = self.0.send(request.json(&domain)).await?;
        let content = response.json::<Domain>().await?;

        Ok(content)
    }

    /// Retrieves a single domain for the authenticated user.
    ///
    /// <https://resend.com/docs/api-reference/domains/get-domain>
    #[maybe_async::maybe_async]
    pub async fn get(&self, domain_id: &str) -> Result<Domain> {
        let path = format!("/domains/{domain_id}");

        let request = self.0.build(Method::GET, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<Domain>().await?;

        Ok(content)
    }

    /// Verifies an existing domain.
    ///
    /// By default all of the domain's records are checked and no request body
    /// is sent. Use [`VerifyDomainOptions::with_scope`] to re-check only
    /// specific records, such as the Forge record.
    ///
    /// <https://resend.com/docs/api-reference/domains/verify-domain>
    #[maybe_async::maybe_async]
    pub async fn verify(
        &self,
        domain_id: &str,
        options: VerifyDomainOptions,
    ) -> Result<VerifyDomainResponse> {
        let path = format!("/domains/{domain_id}/verify");

        let mut request = self.0.build(Method::POST, &path);
        if options.has_scope() {
            request = request.json(&options);
        }
        let response = self.0.send(request).await?;
        let content = response.json::<VerifyDomainResponse>().await?;

        Ok(content)
    }

    /// Retrieves the Domain Connect links that set up the domain's DNS records at its DNS
    /// provider.
    ///
    /// <https://resend.com/docs/api-reference/domains/get-domain-connect-link>
    #[maybe_async::maybe_async]
    pub async fn get_connect_link(&self, domain_id: &str) -> Result<GetDomainConnectLinkResponse> {
        let path = format!("/domains/{domain_id}/connect-link");

        let request = self.0.build(Method::GET, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<GetDomainConnectLinkResponse>().await?;

        Ok(content)
    }

    /// Updates an existing domain.
    ///
    /// <https://resend.com/docs/api-reference/domains/update-domain>
    #[maybe_async::maybe_async]
    pub async fn update(
        &self,
        domain_id: &str,
        update: DomainChanges,
    ) -> Result<UpdateDomainResponse> {
        let path = format!("/domains/{domain_id}");

        let request = self.0.build(Method::PATCH, &path);
        let response = self.0.send(request.json(&update)).await?;
        let content = response.json::<UpdateDomainResponse>().await?;

        Ok(content)
    }

    /// Retrieves a list of domains for the authenticated user.
    ///
    /// - Default limit: no limit (return everything)
    ///
    /// <https://resend.com/docs/api-reference/domains/list-domains>
    #[maybe_async::maybe_async]
    pub async fn list<T>(&self, list_opts: ListOptions<T>) -> Result<ListResponse<Domain>> {
        let request = self.0.build(Method::GET, "/domains").query(&list_opts);
        let response = self.0.send(request).await?;
        let content = response.json::<ListResponse<Domain>>().await?;

        Ok(content)
    }

    /// Removes an existing domain.
    ///
    /// Returns whether the domain was deleted successfully.
    ///
    /// <https://resend.com/docs/api-reference/domains/delete-domain>
    #[maybe_async::maybe_async]
    pub async fn delete(&self, domain_id: &str) -> Result<DeleteDomainResponse> {
        let path = format!("/domains/{domain_id}");

        let request = self.0.build(Method::DELETE, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<DeleteDomainResponse>().await?;

        Ok(content)
    }

    /// Claim a domain that is already verified by another team.
    ///
    /// <https://resend.com/docs/api-reference/domains/claim-domain>
    #[maybe_async::maybe_async]
    pub async fn claim(&self, domain_claim: CreateDomainClaimOptions) -> Result<DomainClaim> {
        let request = self.0.build(Method::POST, "/domains/claim");
        let response = self.0.send(request.json(&domain_claim)).await?;
        let content = response.json::<DomainClaim>().await?;

        Ok(content)
    }

    /// Retrieve the latest claim for a domain.
    ///
    /// <https://resend.com/docs/api-reference/domains/get-domain-claim>
    #[maybe_async::maybe_async]
    pub async fn get_claim(&self, domain_id: &str) -> Result<DomainClaim> {
        let path = format!("/domains/{domain_id}/claim");

        let request = self.0.build(Method::GET, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<DomainClaim>().await?;

        Ok(content)
    }

    /// Trigger DNS verification for a domain claim.
    ///
    /// <https://resend.com/docs/api-reference/domains/verify-domain-claim>
    #[maybe_async::maybe_async]
    pub async fn verify_claim(&self, domain_id: &str) -> Result<DomainClaim> {
        let path = format!("/domains/{domain_id}/claim/verify");

        let request = self.0.build(Method::POST, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<DomainClaim>().await?;

        Ok(content)
    }

    /// Enables Forge on a domain and returns the full domain.
    ///
    /// Enabling an already-migrated domain is idempotent on the API side and
    /// returns the domain's current state. When no custom return path is given, the
    /// server picks a free DNS label.
    ///
    /// <https://resend.com/docs/api-reference/domains/enable-forge>
    #[maybe_async::maybe_async]
    pub async fn enable_forge(
        &self,
        domain_id: &str,
        options: EnableForgeOptions,
    ) -> Result<Domain> {
        let path = format!("/domains/{domain_id}/forge");

        let request = self.0.build(Method::POST, &path);
        let response = self.0.send(request.json(&options)).await?;
        let content = response.json::<Domain>().await?;

        Ok(content)
    }
}

impl fmt::Debug for DomainsSvc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

#[allow(unreachable_pub)]
pub mod types {
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    #[derive(Debug, Copy, Clone, Serialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Tls {
        /// Enforced TLS on the other hand, requires that the email communication must use TLS no
        /// matter what. If the receiving server does not support TLS, the email will not be sent.
        Enforced,
        /// Opportunistic TLS means that it always attempts to make a secure connection to the
        /// receiving mail server. If it can’t establish a secure connection, it sends the message
        /// unencrypted.
        Opportunistic,
    }

    crate::define_id_type!(DomainId);
    crate::define_id_type!(DomainClaimId);

    /// Details of a new [`Domain`].
    #[must_use]
    #[derive(Debug, Clone, Serialize)]
    pub struct CreateDomainOptions {
        /// The name of the domain you want to create.
        #[serde(rename = "name")]
        name: String,
        /// The region where the email will be sent from.
        ///
        /// Possible values are `'us-east-1' | 'eu-west-1' | 'sa-east-1' | 'ap-northeast-1'`.
        #[serde(rename = "region", skip_serializing_if = "Option::is_none")]
        region: Option<Region>,
        /// For advanced use cases, choose a subdomain for the Return-Path address.
        /// The custom return path is used for SPF authentication, DMARC alignment, and handling
        /// bounced emails. Defaults to `send` (i.e., `send.yourdomain.tld`). Avoid setting values
        /// that could undermine credibility (e.g. `testing`), as they may be exposed to recipients.
        #[serde(skip_serializing_if = "Option::is_none")]
        custom_return_path: Option<String>,

        #[serde(skip_serializing_if = "Option::is_none")]
        open_tracking: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        click_tracking: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tracking_subdomain: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tls: Option<Tls>,
        #[serde(skip_serializing_if = "Option::is_none")]
        capabilities: Option<Value>,
    }

    impl CreateDomainOptions {
        /// Creates a new [`CreateDomainOptions`].
        ///
        /// - `name`: The name of the domain you want to create.
        #[inline]
        pub fn new(name: &str) -> Self {
            Self {
                name: name.to_owned(),
                region: None,
                custom_return_path: None,

                open_tracking: None,
                click_tracking: None,
                tracking_subdomain: None,
                tls: None,
                capabilities: None,
            }
        }

        /// The region where the email will be sent from.
        #[inline]
        pub fn with_region(mut self, region: impl Into<Region>) -> Self {
            self.region = Some(region.into());
            self
        }

        /// For advanced use cases, choose a subdomain for the Return-Path address.
        /// The custom return path is used for SPF authentication, DMARC alignment, and handling
        /// bounced emails. Defaults to `send` (i.e., `send.yourdomain.tld`). Avoid setting values
        /// that could undermine credibility (e.g. `testing`), as they may be exposed to recipients.
        #[inline]
        pub fn with_custom_return_path(mut self, custom_return_path: impl Into<String>) -> Self {
            self.custom_return_path = Some(custom_return_path.into());
            self
        }

        #[inline]
        pub fn with_open_tracking(mut self, open_tracking: bool) -> Self {
            self.open_tracking = Some(open_tracking);
            self
        }

        #[inline]
        pub fn with_click_tracking(mut self, click_tracking: bool) -> Self {
            self.click_tracking = Some(click_tracking);
            self
        }

        #[inline]
        pub fn with_tracking_subdomain(mut self, tracking_subdomain: impl Into<String>) -> Self {
            self.tracking_subdomain = Some(tracking_subdomain.into());
            self
        }

        #[inline]
        pub fn with_tls(mut self, tls: Tls) -> Self {
            self.tls = Some(tls);
            self
        }

        #[inline]
        pub fn with_capabilities(mut self, capabilities: Value) -> Self {
            self.capabilities = Some(capabilities);
            self
        }
    }

    /// Region where [`CreateEmailBaseOptions`]s will be sent from.
    ///
    /// Possible values are 'us-east-1' | 'eu-west-1' | 'sa-east-1' | 'ap-northeast-1'.
    ///
    /// [`CreateEmailBaseOptions`]: crate::types::CreateEmailBaseOptions
    #[non_exhaustive]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum Region {
        /// 'us-east-1'
        #[serde(rename = "us-east-1")]
        UsEast1,
        /// 'eu-west-1'
        #[serde(rename = "eu-west-1")]
        EuWest1,
        /// 'sa-east-1'
        #[serde(rename = "sa-east-1")]
        SaEast1,
        /// 'ap-northeast-1'
        #[serde(rename = "ap-northeast-1")]
        ApNorthEast1,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DomainSpfRecord {
        /// The name of the record.
        pub name: String,
        /// The value of the record.
        pub value: String,
        /// The type of record.
        #[serde(rename = "type")]
        pub r#type: SpfRecordType,
        /// The time to live for the record.
        pub ttl: String,
        /// The status of the record.
        pub status: DomainRecordStatus,

        pub routing_policy: Option<String>,
        pub priority: Option<i32>,
        pub proxy_status: Option<ProxyStatus>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DomainDkimRecord {
        /// The name of the record.
        pub name: String,
        /// The value of the record.
        pub value: String,
        /// The type of record.
        #[serde(rename = "type")]
        pub r#type: DkimRecordType,
        /// The time to live for the record.
        pub ttl: String,
        /// The status of the record.
        pub status: DomainRecordStatus,

        pub routing_policy: Option<String>,
        pub priority: Option<i32>,
        pub proxy_status: Option<ProxyStatus>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ReceivingRecord {
        /// The name of the record.
        pub name: String,
        /// The value of the record.
        pub value: String,
        /// The type of record.
        #[serde(rename = "type")]
        pub r#type: ReceivingRecordType,
        /// The time to live for the record.
        pub ttl: String,
        /// The status of the record.
        pub status: DomainRecordStatus,

        pub priority: i32,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TrackingRecord {
        /// The name of the record.
        pub name: String,
        /// The value of the record.
        pub value: String,
        /// The type of record.
        #[serde(rename = "type")]
        pub r#type: TrackingRecordType,
        /// The time to live for the record.
        pub ttl: String,
        /// The status of the record.
        pub status: DomainRecordStatus,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TrackingCaaRecord {
        /// The name of the record.
        pub name: String,
        /// The value of the record (e.g. `0 issue "amazon.com"`).
        pub value: String,
        /// The type of record.
        #[serde(rename = "type")]
        pub r#type: TrackingCaaRecordType,
        /// The time to live for the record.
        pub ttl: String,
        /// The status of the record.
        pub status: DomainRecordStatus,
    }

    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    pub enum ReceivingRecordType {
        #[allow(clippy::upper_case_acronyms)]
        MX,
    }

    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    pub enum TrackingRecordType {
        #[allow(clippy::upper_case_acronyms)]
        CNAME,
    }

    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    pub enum TrackingCaaRecordType {
        #[allow(clippy::upper_case_acronyms)]
        CAA,
    }

    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    pub enum ProxyStatus {
        Enable,
        Disable,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[non_exhaustive]
    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum DomainStatus {
        Pending,
        Verified,
        Failed,
        NotStarted,
        PartiallyVerified,
        PartiallyFailed,
        /// A previously verified domain is missing a required DNS record.
        TemporaryFailure,
        /// A status this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[non_exhaustive]
    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum DomainRecordStatus {
        Pending,
        Verified,
        Failed,
        TemporaryFailure,
        NotStarted,
        /// A status this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    pub enum SpfRecordType {
        MX,
        #[allow(clippy::upper_case_acronyms)]
        TXT,
        #[allow(clippy::upper_case_acronyms)]
        CNAME,
    }

    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    pub enum DkimRecordType {
        #[allow(clippy::upper_case_acronyms)]
        CNAME,
        #[allow(clippy::upper_case_acronyms)]
        TXT,
    }

    /// Individual [`Domain`] record.
    #[non_exhaustive]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "record")]
    pub enum DomainRecord {
        #[serde(rename = "SPF")]
        DomainSpfRecord(DomainSpfRecord),
        #[serde(rename = "DKIM")]
        DomainDkimRecord(DomainDkimRecord),
        #[serde(rename = "Receiving MX", alias = "Receiving")]
        ReceivingRecord(ReceivingRecord),
        #[serde(rename = "Tracking")]
        TrackingRecord(TrackingRecord),
        #[serde(rename = "TrackingCAA")]
        TrackingCaaRecord(TrackingCaaRecord),
        /// A record type this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    /// Details of an existing domain.
    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Domain {
        /// The ID of the domain.
        pub id: DomainId,
        /// The name of the domain.
        pub name: String,
        /// The status of the domain.
        pub status: DomainStatus,

        /// The date and time the domain was created.
        pub created_at: String,
        /// The region where the domain is hosted.
        pub region: Region,
        /// The records of the domain.
        pub records: Option<Vec<DomainRecord>>,

        pub capabilities: DomainCapabilities,

        /// Whether open tracking is enabled for this domain.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub open_tracking: Option<bool>,
        /// Whether click tracking is enabled for this domain.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub click_tracking: Option<bool>,
    }

    #[must_use]
    #[derive(Debug, Clone, Copy, Serialize, Deserialize)]
    pub struct DomainCapabilities {
        pub sending: DomainCapabilityStatus,
        pub receiving: DomainCapabilityStatus,
    }

    #[non_exhaustive]
    #[derive(Debug, Clone, Copy, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum DomainCapabilityStatus {
        Enabled,
        Disabled,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct VerifyDomainResponse {
        /// The ID of the domain.
        #[allow(dead_code)]
        pub id: DomainId,
    }

    /// Domain Connect links for a [`Domain`].
    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(
        try_from = "RawGetDomainConnectLinkResponse",
        into = "RawGetDomainConnectLinkResponse"
    )]
    pub enum GetDomainConnectLinkResponse {
        /// The domain's DNS provider supports Domain Connect.
        Supported {
            /// The name of the DNS provider (e.g. `cloudflare`).
            dns_provider: String,
            /// The links that apply the domain's DNS records at the DNS provider.
            links: Vec<DomainConnectLink>,
        },
        /// The domain's DNS provider does not support Domain Connect.
        Unsupported,
    }

    #[derive(Serialize, Deserialize)]
    struct RawGetDomainConnectLinkResponse {
        supported: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        dns_provider: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        links: Option<Vec<DomainConnectLink>>,
    }

    impl TryFrom<RawGetDomainConnectLinkResponse> for GetDomainConnectLinkResponse {
        type Error = &'static str;

        fn try_from(raw: RawGetDomainConnectLinkResponse) -> Result<Self, Self::Error> {
            if !raw.supported {
                return Ok(Self::Unsupported);
            }

            match (raw.dns_provider, raw.links) {
                (Some(dns_provider), Some(links)) => Ok(Self::Supported {
                    dns_provider,
                    links,
                }),
                _ => Err("a supported connect link requires `dns_provider` and `links`"),
            }
        }
    }

    impl From<GetDomainConnectLinkResponse> for RawGetDomainConnectLinkResponse {
        fn from(response: GetDomainConnectLinkResponse) -> Self {
            match response {
                GetDomainConnectLinkResponse::Supported {
                    dns_provider,
                    links,
                } => Self {
                    supported: true,
                    dns_provider: Some(dns_provider),
                    links: Some(links),
                },
                GetDomainConnectLinkResponse::Unsupported => Self {
                    supported: false,
                    dns_provider: None,
                    links: None,
                },
            }
        }
    }

    /// A Domain Connect link for a [`Domain`].
    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DomainConnectLink {
        /// Which of the domain's records the link sets up.
        pub purpose: DomainConnectLinkPurpose,
        /// The URL that opens the DNS provider's Domain Connect flow.
        pub url: String,
    }

    /// The records a [`DomainConnectLink`] sets up.
    #[non_exhaustive]
    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum DomainConnectLinkPurpose {
        Mail,
        Tracking,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    /// Record scope for [`VerifyDomainOptions`].
    #[derive(Debug, Copy, Clone, Serialize)]
    #[serde(rename_all = "snake_case")]
    pub enum VerifyDomainScope {
        Forge,
    }

    /// Options for verifying a [`Domain`].
    #[must_use]
    #[derive(Debug, Default, Clone, Serialize)]
    pub struct VerifyDomainOptions {
        #[serde(skip_serializing_if = "Option::is_none")]
        scope: Option<Vec<VerifyDomainScope>>,
    }

    impl VerifyDomainOptions {
        /// Creates a new [`VerifyDomainOptions`].
        #[inline]
        pub fn new() -> Self {
            Self::default()
        }

        /// Limits the check to specific records. Pass
        /// [`VerifyDomainScope::Forge`] to verify only the Forge record and
        /// leave the other records untouched; this requires Forge to be
        /// enabled on the domain. When no scope is given, all records are
        /// checked.
        #[inline]
        pub fn with_scope(mut self, scope: impl IntoIterator<Item = VerifyDomainScope>) -> Self {
            let scope = scope.into_iter().collect::<Vec<_>>();
            self.scope = (!scope.is_empty()).then_some(scope);
            self
        }

        pub(crate) fn has_scope(&self) -> bool {
            self.scope.is_some()
        }
    }

    /// List of changes to apply to a [`Domain`].
    #[must_use]
    #[derive(Debug, Default, Clone, Serialize)]
    pub struct DomainChanges {
        /// Enable or disable click tracking for the domain.
        #[serde(skip_serializing_if = "Option::is_none")]
        click_tracking: Option<bool>,
        /// Enable or disable open tracking for the domain.
        #[serde(skip_serializing_if = "Option::is_none")]
        open_tracking: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tls: Option<Tls>,
        #[serde(skip_serializing_if = "Option::is_none")]
        capabilities: Option<DomainCapabilities>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tracking_subdomain: Option<String>,
    }

    impl DomainChanges {
        /// Creates a new [`DomainChanges`].
        #[inline]
        pub fn new() -> Self {
            Self::default()
        }

        /// Toggles the click tracking to `enable`.
        #[inline]
        pub const fn with_click_tracking(mut self, enable: bool) -> Self {
            self.click_tracking = Some(enable);
            self
        }

        /// Toggles the open tracing to `enable`.
        #[inline]
        pub const fn with_open_tracking(mut self, enable: bool) -> Self {
            self.open_tracking = Some(enable);
            self
        }

        /// Changes the TLS configuration.
        #[inline]
        pub const fn with_tls(mut self, tls: Tls) -> Self {
            self.tls = Some(tls);
            self
        }

        #[inline]
        pub fn with_tracking_subdomain(mut self, tracking_subdomain: impl Into<String>) -> Self {
            self.tracking_subdomain = Some(tracking_subdomain.into());
            self
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UpdateDomainResponse {
        /// The ID of the updated domain.
        pub id: DomainId,
    }

    /// Options for enabling Forge on a [`Domain`].
    #[must_use]
    #[derive(Debug, Default, Clone, Serialize)]
    pub struct EnableForgeOptions {
        /// Subdomain for the Return-Path address. When omitted, the server
        /// picks a free DNS label. It is set once and cannot be changed afterwards.
        #[serde(skip_serializing_if = "Option::is_none")]
        custom_return_path: Option<String>,
    }

    impl EnableForgeOptions {
        /// Creates a new [`EnableForgeOptions`].
        #[inline]
        pub fn new() -> Self {
            Self::default()
        }

        /// Subdomain for the Return-Path address. When omitted, the server
        /// picks a free DNS label. It is set once and cannot be changed afterwards.
        #[inline]
        pub fn with_custom_return_path(mut self, custom_return_path: impl Into<String>) -> Self {
            self.custom_return_path = Some(custom_return_path.into());
            self
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DeleteDomainResponse {
        /// The ID of the domain.
        pub id: DomainId,
        /// Indicates whether the domain was deleted successfully.
        pub deleted: bool,
    }

    /// Details of a new [`DomainClaim`].
    #[must_use]
    #[derive(Debug, Clone, Serialize)]
    pub struct CreateDomainClaimOptions {
        #[serde(rename = "name")]
        name: String,
        #[serde(rename = "region", skip_serializing_if = "Option::is_none")]
        region: Option<Region>,
        #[serde(skip_serializing_if = "Option::is_none")]
        custom_return_path: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        open_tracking: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        click_tracking: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tracking_subdomain: Option<String>,
    }

    impl CreateDomainClaimOptions {
        pub fn new(name: &str) -> Self {
            Self {
                name: name.to_owned(),
                region: None,
                custom_return_path: None,
                open_tracking: None,
                click_tracking: None,
                tracking_subdomain: None,
            }
        }

        /// The region where the email will be sent from.
        #[inline]
        pub fn with_region(mut self, region: impl Into<Region>) -> Self {
            self.region = Some(region.into());
            self
        }

        /// For advanced use cases, choose a subdomain for the Return-Path address.
        /// The custom return path is used for SPF authentication, DMARC alignment, and handling
        /// bounced emails. Defaults to `send` (i.e., `send.yourdomain.tld`). Avoid setting values
        /// that could undermine credibility (e.g. `testing`), as they may be exposed to recipients.
        #[inline]
        pub fn with_custom_return_path(mut self, custom_return_path: impl Into<String>) -> Self {
            self.custom_return_path = Some(custom_return_path.into());
            self
        }

        #[inline]
        pub fn with_open_tracking(mut self, open_tracking: bool) -> Self {
            self.open_tracking = Some(open_tracking);
            self
        }

        #[inline]
        pub fn with_click_tracking(mut self, click_tracking: bool) -> Self {
            self.click_tracking = Some(click_tracking);
            self
        }

        #[inline]
        pub fn with_tracking_subdomain(mut self, tracking_subdomain: impl Into<String>) -> Self {
            self.tracking_subdomain = Some(tracking_subdomain.into());
            self
        }
    }

    #[non_exhaustive]
    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum DomainClaimStatus {
        Pending,
        Verified,
        Completed,
        Blocked,
        Expired,
        Superseded,
        Canceled,
        Failed,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[non_exhaustive]
    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum DomainClaimBlockedReason {
        GracePeriod,
        RecentOwnerActivity,
        PendingScheduledEmails,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[derive(Debug, Copy, Clone, Serialize, Deserialize)]
    pub enum DomainClaimRecordType {
        #[allow(clippy::upper_case_acronyms)]
        TXT,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DomainClaimRecord {
        #[serde(rename = "type")]
        pub r#type: DomainClaimRecordType,
        pub name: String,
        pub value: String,
        pub ttl: String,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DomainClaim {
        pub id: DomainClaimId,
        pub name: String,
        pub status: DomainClaimStatus,
        pub domain_id: Option<String>,
        pub region: Option<Region>,
        pub record: DomainClaimRecord,
        pub blocked_reason: Option<DomainClaimBlockedReason>,
        pub failure_reason: Option<String>,
        pub created_at: String,
        pub expires_at: String,
    }
}

#[cfg(test)]
#[allow(clippy::needless_return)]
mod test {
    #[cfg(not(feature = "blocking"))]
    use crate::{
        domains::types::DeleteDomainResponse,
        domains::types::{CreateDomainOptions, DomainChanges, Tls},
        list_opts::ListOptions,
        test::{CLIENT, DebugResult, retry},
    };

    #[tokio_shared_rt::test(shared = true)]
    #[serial_test::serial]
    #[cfg(not(feature = "blocking"))]
    async fn all() -> DebugResult<()> {
        let resend = &*CLIENT;

        // Create
        let domain = resend
            .domains
            .create(CreateDomainOptions::new("resend-rust.com"))
            .await?;

        std::thread::sleep(std::time::Duration::from_secs(4));

        // List.
        let list = resend.domains.list(ListOptions::default()).await?;
        assert_eq!(list.len(), 1);

        // Get
        let domain = resend.domains.get(&domain.id).await?;

        // Get connect link
        let _connect_link = resend.domains.get_connect_link(&domain.id).await?;

        // Update
        let updates = DomainChanges::new()
            .with_open_tracking(false)
            .with_click_tracking(true)
            .with_tls(Tls::Enforced);

        std::thread::sleep(std::time::Duration::from_secs(4));
        let f = async || resend.domains.update(&domain.id, updates.clone()).await;
        let domain = retry(f, 5, std::time::Duration::from_secs(2)).await?;
        std::thread::sleep(std::time::Duration::from_secs(4));

        // Delete
        let f = async || resend.domains.delete(&domain.id).await;
        let resp: DeleteDomainResponse = retry(f, 5, std::time::Duration::from_secs(2)).await?;

        assert!(resp.deleted);

        // List.
        let list = resend.domains.list(ListOptions::default()).await?;
        assert!(list.is_empty());

        Ok(())
    }

    #[test]
    #[allow(clippy::indexing_slicing)]
    fn deserialize_domain_with_tracking_caa_record() {
        use crate::domains::types::{Domain, DomainRecord};

        let json = r#"{
            "object": "domain",
            "id": "7c2a439f-d5fc-4dc1-8bab-ced17f14c972",
            "name": "namingishard.dev",
            "created_at": "2026-04-14 11:16:24.808219+00",
            "status": "verified",
            "capabilities": { "sending": "enabled", "receiving": "disabled" },
            "records": [
                {
                    "record": "Tracking",
                    "type": "CNAME",
                    "name": "links",
                    "value": "links1.resend-dns-staging.com",
                    "ttl": "Auto",
                    "status": "verified"
                },
                {
                    "record": "TrackingCAA",
                    "name": "",
                    "type": "CAA",
                    "ttl": "Auto",
                    "value": "0 issue \"amazon.com\"",
                    "status": "verified"
                }
            ],
            "region": "eu-west-1"
        }"#;

        let domain: Domain = serde_json::from_str(json).expect("domain deserializes");
        let records = domain.records.expect("records present");
        assert_eq!(records.len(), 2);
        assert!(matches!(records[0], DomainRecord::TrackingRecord(_)));
        assert!(matches!(records[1], DomainRecord::TrackingCaaRecord(_)));
    }

    #[test]
    fn deserialize_domain_with_tracking_fields() {
        use crate::domains::types::Domain;

        let json = r#"{
            "object": "domain",
            "id": "fd61172c-cafc-40f5-b049-b45947779a29",
            "name": "resend.com",
            "status": "verified",
            "created_at": "2023-06-21 06:10:36.144+00",
            "region": "us-east-1",
            "capabilities": { "sending": "enabled", "receiving": "disabled" },
            "open_tracking": true,
            "click_tracking": false
        }"#;

        let domain: Domain = serde_json::from_str(json).expect("domain deserializes");
        assert_eq!(domain.open_tracking, Some(true));
        assert_eq!(domain.click_tracking, Some(false));
    }

    #[test]
    fn deserialize_partially_verified_domain() {
        use crate::domains::types::{Domain, DomainStatus};

        let json = r#"{
            "object": "domain",
            "id": "fd61172c-cafc-40f5-b049-b45947779a29",
            "name": "resend.com",
            "status": "partially_verified",
            "created_at": "2023-06-21 06:10:36.144+00",
            "region": "us-east-1",
            "capabilities": { "sending": "enabled", "receiving": "disabled" }
        }"#;

        let domain: Domain = serde_json::from_str(json).expect("domain deserializes");
        assert!(matches!(domain.status, DomainStatus::PartiallyVerified));
    }

    #[test]
    fn deserialize_partially_failed_domain() {
        use crate::domains::types::{Domain, DomainStatus};

        let json = r#"{
            "object": "domain",
            "id": "fd61172c-cafc-40f5-b049-b45947779a29",
            "name": "resend.com",
            "status": "partially_failed",
            "created_at": "2023-06-21 06:10:36.144+00",
            "region": "us-east-1",
            "capabilities": { "sending": "enabled", "receiving": "enabled" }
        }"#;

        let domain: Domain = serde_json::from_str(json).expect("domain deserializes");
        assert!(matches!(domain.status, DomainStatus::PartiallyFailed));
    }

    #[test]
    fn deserialize_domain_statuses() {
        use crate::domains::types::Domain;

        for (status, expected) in [
            ("temporary_failure", "temporary_failure"),
            ("future_status", "unknown"),
        ] {
            let domain: Domain = serde_json::from_value(serde_json::json!({
                "id": "fd61172c-cafc-40f5-b049-b45947779a29",
                "name": "resend.com",
                "status": status,
                "created_at": "2023-06-21 06:10:36.144+00",
                "region": "us-east-1",
                "capabilities": { "sending": "enabled", "receiving": "disabled" }
            }))
            .unwrap_or_else(|err| panic!("domain with status {status} deserializes: {err}"));

            assert_eq!(
                serde_json::to_value(domain.status).expect("Domain serializes"),
                expected
            );
        }
    }

    #[test]
    fn deserialize_domain_record_statuses() {
        use crate::domains::types::{Domain, DomainRecord, DomainRecordStatus};

        let domain: Domain = serde_json::from_value(serde_json::json!({
            "id": "fd61172c-cafc-40f5-b049-b45947779a29",
            "name": "resend.com",
            "status": "verified",
            "created_at": "2023-06-21 06:10:36.144+00",
            "region": "us-east-1",
            "capabilities": { "sending": "enabled", "receiving": "disabled" },
            "records": [
                {
                    "record": "SPF",
                    "name": "send",
                    "value": "v=spf1 include:amazonses.com ~all",
                    "type": "TXT",
                    "ttl": "Auto",
                    "status": "temporary_failure"
                },
                {
                    "record": "SPF",
                    "name": "send",
                    "value": "v=spf1 include:amazonses.com ~all",
                    "type": "TXT",
                    "ttl": "Auto",
                    "status": "future_status"
                }
            ]
        }))
        .expect("domain deserializes");

        let records = domain.records.expect("records present");
        let mut statuses = records.iter().map(|record| match record {
            DomainRecord::DomainSpfRecord(record) => record.status,
            other => panic!("expected an SPF record, got {other:?}"),
        });

        assert!(
            statuses
                .next()
                .is_some_and(|status| matches!(status, DomainRecordStatus::TemporaryFailure))
        );
        assert!(
            statuses
                .next()
                .is_some_and(|status| matches!(status, DomainRecordStatus::Unknown))
        );
        assert!(statuses.next().is_none());
    }

    #[test]
    fn deserialize_unknown_domain_record() {
        use crate::domains::types::DomainRecord;

        let record: DomainRecord = serde_json::from_value(serde_json::json!({
            "record": "future_record"
        }))
        .expect("unknown domain record deserializes");
        assert!(matches!(record, DomainRecord::Unknown));
    }

    #[test]
    fn deserialize_supported_connect_link() {
        use crate::domains::types::{DomainConnectLinkPurpose, GetDomainConnectLinkResponse};

        let response: GetDomainConnectLinkResponse = serde_json::from_value(serde_json::json!({
            "object": "connect_link",
            "supported": true,
            "dns_provider": "cloudflare",
            "links": [
                {
                    "purpose": "mail",
                    "url": "https://dash.cloudflare.com/domainconnect/v2/domainTemplates/providers/resend.com/services/mail-send-and-receive-hybrid/apply?domain=example.com"
                },
                {
                    "purpose": "tracking",
                    "url": "https://dash.cloudflare.com/domainconnect/v2/domainTemplates/providers/resend.com/services/tracking/apply?domain=example.com"
                }
            ]
        }))
        .expect("supported connect link deserializes");

        let GetDomainConnectLinkResponse::Supported {
            dns_provider,
            links,
        } = response
        else {
            panic!("expected a supported connect link, got {response:?}");
        };
        assert_eq!(dns_provider, "cloudflare");
        let purposes = links.iter().map(|link| link.purpose).collect::<Vec<_>>();
        assert!(matches!(
            purposes.as_slice(),
            [
                DomainConnectLinkPurpose::Mail,
                DomainConnectLinkPurpose::Tracking
            ]
        ));
    }

    #[test]
    fn deserialize_unsupported_connect_link() {
        use crate::domains::types::GetDomainConnectLinkResponse;

        let response: GetDomainConnectLinkResponse = serde_json::from_value(serde_json::json!({
            "object": "connect_link",
            "supported": false
        }))
        .expect("unsupported connect link deserializes");

        assert!(matches!(
            response,
            GetDomainConnectLinkResponse::Unsupported
        ));
    }

    #[test]
    fn reject_supported_connect_link_without_links() {
        use crate::domains::types::GetDomainConnectLinkResponse;

        let response = serde_json::from_value::<GetDomainConnectLinkResponse>(serde_json::json!({
            "object": "connect_link",
            "supported": true,
            "dns_provider": "cloudflare"
        }));

        assert!(response.is_err());
    }

    #[test]
    fn serialize_enable_forge_body() {
        use crate::domains::types::EnableForgeOptions;

        let empty = serde_json::to_value(EnableForgeOptions::new()).expect("serializes");
        assert_eq!(empty, serde_json::json!({}));

        let with_custom_return_path =
            serde_json::to_value(EnableForgeOptions::new().with_custom_return_path("send"))
                .expect("serializes");
        assert_eq!(
            with_custom_return_path,
            serde_json::json!({ "custom_return_path": "send" })
        );
    }

    #[test]
    fn serialize_scoped_verify_body() {
        use crate::domains::types::{VerifyDomainOptions, VerifyDomainScope};

        assert!(!VerifyDomainOptions::new().has_scope());
        assert!(!VerifyDomainOptions::new().with_scope([]).has_scope());

        let scoped = VerifyDomainOptions::new().with_scope([VerifyDomainScope::Forge]);
        assert!(scoped.has_scope());
        assert_eq!(
            serde_json::to_value(scoped).expect("serializes"),
            serde_json::json!({ "scope": ["forge"] })
        );
    }

    #[test]
    fn deserialize_domain_claim() {
        use crate::domains::types::{DomainClaim, DomainClaimRecordType, DomainClaimStatus};

        let claim: DomainClaim = serde_json::from_value(serde_json::json!({
            "object": "domain_claim",
            "id": "dc_123",
            "name": "example.com",
            "status": "pending",
            "domain_id": null,
            "region": "us-east-1",
            "record": {
                "type": "TXT",
                "name": "example.com",
                "value": "resend-domain-verification=abc123",
                "ttl": "Auto"
            },
            "blocked_reason": null,
            "failure_reason": null,
            "created_at": "2026-01-01T00:00:00Z",
            "expires_at": "2026-01-08T00:00:00Z"
        }))
        .expect("domain claim deserializes");

        assert!(matches!(claim.status, DomainClaimStatus::Pending));
        assert!(matches!(claim.record.r#type, DomainClaimRecordType::TXT));
        assert_eq!(
            serde_json::to_value(claim.record.r#type).expect("serializes"),
            serde_json::json!("TXT")
        );
    }

    #[test]
    fn deserialize_receiving_record() {
        use crate::domains::types::DomainRecord;

        // REST responses use `Receiving`, `domain.*` webhooks document `Receiving MX`.
        for record in ["Receiving", "Receiving MX"] {
            let parsed: DomainRecord = serde_json::from_value(serde_json::json!({
                "record": record,
                "name": "inbound",
                "value": "inbound-smtp.us-east-1.amazonaws.com",
                "type": "MX",
                "ttl": "Auto",
                "status": "not_started",
                "priority": 10
            }))
            .expect("domain record deserializes");

            assert!(
                matches!(parsed, DomainRecord::ReceivingRecord(_)),
                "{record}: {parsed:?}"
            );
        }
    }
}
