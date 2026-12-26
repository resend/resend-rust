#![forbid(unsafe_code)]
#![doc(test(attr(deny(unused_imports))))]
#![doc = include_str!("../README.md")]
//! ### Rate Limits
//!
//! Resend implements rate limiting on their API which can sometimes get in the way of whatever
//! you are trying to do. This crate handles that in 2 ways:
//!
//! - Firstly *all* requests made by the [`Resend`] client are automatically rate limited to
//!   9 req/1.1s to avoid collisions with the 10 req/s limit that Resend imposes at the time of
//!   writing this. This can be changed globally with the `RESEND_RATE_LIMIT` environment variable
//!   (by default it is set to `9`), or per client with [`ConfigBuilder::rate_limit`]. Passing
//!   `None` to that method disables the client-side limiter for that client.
//!
//!   Note that the client can be safely cloned as well as used in async/parallel contexts and the
//!   rate limit will work as intended. The only exception to this is creating 2 clients via the
//!   [`Resend::new`] or [`Resend::with_client`] methods which should be avoided, use `.clone()`
//!   instead.
//!
//! - Secondly, a couple of helper methods as well as macros are implemented in the [`rate_limit`]
//!   module that allow catching rate limit errors and retrying the request instead of failing.
//!
//!   These were implemented to handle cases where this crate is used in a horizontally scaled
//!   environment and thus needs to work on different machines at the same time in which case the
//!   internal rate limits alone cannot guarantee that there will be no rate limit errors.
//!
//!   As long as only one program is interacting with the Resend servers on your behalf, this
//!   module does not need to be used.
//!
//! ### Examples
//!
//! ```rust,no_run
//! use resend_rs::types::{CreateEmailBaseOptions, Tag};
//! use resend_rs::{Resend, Result};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     // Reads RESEND_API_KEY from the environment
//!     let resend = Resend::default();
//!
//!     let from = "Acme <onboarding@a.dev>";
//!     let to = ["delivered@resend.dev"];
//!     let subject = "Hello World!";
//!
//!     let email = CreateEmailBaseOptions::new(from, to, subject)
//!         .with_text("Hello World!")
//!         .with_tag(Tag::new("hello", "world"));
//!
//!     let id = resend.emails.send(email).await?.id;
//!     println!("id: {id}");
//!     Ok(())
//! }
//!
//! ```

pub use client::Resend;
pub use config::{Config, ConfigBuilder};
pub use reqwest::Method;
pub use serde_json::{Value, json};
pub use transport::RequestExecutor;

#[cfg(all(not(feature = "reqwest-middleware"), not(feature = "blocking")))]
pub(crate) use reqwest::RequestBuilder;
#[cfg(feature = "blocking")]
pub(crate) use reqwest::blocking::RequestBuilder;
#[cfg(all(feature = "reqwest-middleware", not(feature = "blocking")))]
pub(crate) use reqwest_middleware::RequestBuilder;

mod api_keys;
mod automations;
mod batch;
mod broadcasts;
mod client;
mod config;
mod contacts;
mod domains;
mod emails;
mod error;
pub mod events;
pub mod idempotent;
mod inboxes;
pub mod list_opts;
mod logs;
mod oauth;
pub mod rate_limit;
mod receiving;
mod security_checks;
mod segments;
mod suppressions;
mod templates;
mod topics;
mod transport;
mod usage;
mod webhooks;

pub mod services {
    //! `Resend` API services.

    pub use super::api_keys::ApiKeysSvc;
    pub use super::automations::AutomationsSvc;
    pub use super::batch::BatchSvc;
    pub use super::broadcasts::BroadcastsSvc;
    pub use super::contacts::ContactsSvc;
    pub use super::domains::DomainsSvc;
    pub use super::emails::EmailsSvc;
    pub use super::inboxes::InboxesSvc;
    pub use super::logs::LogsSvc;
    pub use super::oauth::OAuthSvc;
    pub use super::receiving::ReceivingSvc;
    pub use super::security_checks::SecurityChecksSvc;
    pub use super::segments::SegmentsSvc;
    pub use super::suppressions::SuppressionsSvc;
    pub use super::templates::TemplateSvc;
    pub use super::topics::TopicsSvc;
    pub use super::usage::UsageSvc;
}

pub mod types {
    //! Request and response types.

    pub use super::api_keys::types::{
        ApiKey, ApiKeyId, ApiKeyToken, CreateApiKeyOptions, Permission, UpdateApiKeyOptions,
        UpdateApiKeyResponse,
    };
    pub use super::automations::types::{
        AddToSegmentStepConfig, Automation, AutomationId, AutomationMinimal, AutomationRun,
        AutomationRunId, AutomationRunStatus, AutomationRunStep, AutomationRunStepStatus,
        AutomationStatus, AutomationTemplate, CancelAutomationRunResponse, Connection,
        ConnectionType, CreateAutomationOptions, CreateAutomationResponse, DelayStepConfig,
        DeleteAutomationResponse, DuplicateAutomationResponse, RetryAutomationRunResponse,
        SendEmailStepConfig, SkipRepeatsStepConfig, Step, StopAutomationOptions,
        StopAutomationResponse, TopicUpdateStepConfig, TriggerStepConfig, UpdateAutomationOptions,
        UpdateAutomationResponse, WaitForEventStepConfig,
    };
    pub use super::batch::types::{
        BatchValidation, PermissiveBatchErrors, SendEmailBatchPermissiveResponse,
        SendEmailBatchResponse,
    };
    pub use super::broadcasts::types::{
        Broadcast, BroadcastClickedLink, BroadcastId, BroadcastRecipient,
        BroadcastRecipientBounceType, BroadcastRecipientClickedLink, BroadcastRecipientEventType,
        CancelBroadcastResponse, CreateBroadcastOptions, CreateBroadcastResponse,
        DuplicateBroadcastResponse, ListRecipientsOptions, RemoveBroadcastResponse,
        SendBroadcastOptions, SendBroadcastResponse, UpdateBroadcastOptions,
        UpdateBroadcastResponse,
    };
    pub use super::contacts::types::{
        AddContactSegmentResponse, Contact, ContactChanges, ContactId, ContactImport,
        ContactImportColumnMap, ContactImportCounts, ContactImportId, ContactImportOnConflict,
        ContactImportPropertyMapping, ContactImportPropertyType, ContactImportStatus,
        ContactImportTopic, ContactImportTopicSubscription, ContactProperty,
        ContactPropertyChanges, ContactPropertyId, ContactTopic, CreateContactImportOptions,
        CreateContactImportResponse, CreateContactOptions, CreateContactPropertyOptions,
        CreateContactPropertyResponse, DeleteContactPropertyResponse, PropertyType,
        RemoveContactSegmentResponse, SegmentObject, UpdateContactPropertyResponse,
        UpdateContactTopicOptions,
    };
    pub use super::domains::types::{
        CreateDomainClaimOptions, CreateDomainOptions, DkimRecordType, Domain, DomainCapabilities,
        DomainCapabilityStatus, DomainChanges, DomainClaim, DomainClaimBlockedReason,
        DomainClaimId, DomainClaimRecord, DomainClaimRecordType, DomainClaimStatus,
        DomainConnectLink, DomainConnectLinkPurpose, DomainDkimRecord, DomainId, DomainRecord,
        DomainRecordStatus, DomainSpfRecord, DomainStatus, EnableForgeOptions,
        GetDomainConnectLinkResponse, ProxyStatus, ReceivingRecord, ReceivingRecordType, Region,
        SpfRecordType, Tls, UpdateDomainResponse, VerifyDomainOptions, VerifyDomainResponse,
        VerifyDomainScope,
    };
    pub use super::emails::types::{
        Attachment, CancelScheduleResponse, ContentDisposition, ContentOrPath, CreateAttachment,
        CreateEmailBaseOptions, CreateEmailResponse, Dimension, Email, EmailEvent, EmailId,
        EmailMetrics, EmailMetricsDataPoint, EmailTemplate, GetEmailMetricsOptions, Metric,
        MetricsGranularity, ShareEmailOptions, ShareEmailResponse, Tag, UpdateEmailOptions,
        UpdateEmailResponse,
    };
    pub use super::error::types::{ErrorKind, ErrorResponse};
    pub use super::events::types::{
        ContactIdOrEmail, CreateEventOptions, CreateEventResponse, DeleteEventResponse,
        GetEventResponse, SendEventOptions, SendEventResponse, UpdateEventOptions,
        UpdateEventResponse,
    };
    pub use super::inboxes::types::{
        CreateInboxDraftAttachment, CreateInboxDraftOptions, CreateInboxDraftResponse,
        CreateInboxLabelOptions, CreateInboxLabelResponse, CreateInboxOptions, CreateInboxResponse,
        DeleteInboxDraftResponse, DeleteInboxLabelResponse, DeleteInboxResponse,
        DeleteInboxThreadResponse, ForwardInboxThreadEmailOptions, ForwardInboxThreadEmailResponse,
        Inbox, InboxAgent, InboxAgentAction, InboxAgentId, InboxAgentTone, InboxDraft,
        InboxDraftAttachment, InboxDraftId, InboxDraftListItem, InboxDraftType,
        InboxEmailDirection, InboxFolder, InboxId, InboxLabel, InboxLabelId, InboxListItem,
        InboxThread, InboxThreadEmail, InboxThreadEmailAttachment, InboxThreadEmailId,
        InboxThreadId, InboxThreadLabel, InboxThreadSearchResult, InboxThreadSummary,
        ListInboxLabelsResponse, ListInboxThreadLabelsResponse, ListInboxThreadsOptions,
        ReplyInboxThreadEmailOptions, ReplyInboxThreadEmailResponse, SearchInboxThreadsOptions,
        SendInboxDraftOptions, SendInboxDraftResponse, UpdateInboxAgentOptions,
        UpdateInboxAgentResponse, UpdateInboxDraftOptions, UpdateInboxDraftResponse,
        UpdateInboxLabelOptions, UpdateInboxLabelResponse, UpdateInboxOptions, UpdateInboxResponse,
        UpdateInboxThreadFolder, UpdateInboxThreadOptions,
    };
    pub use super::logs::types::{Log, LogId};
    pub use super::oauth::types::{
        ClientId, OAuthGrant, OAuthGrantClient, OAuthGrantId, RevokeOAuthGrantResponse,
    };
    pub use super::receiving::types::{
        ForwardInboundEmailResponse, ForwardReceivingEmail, GetInboundEmailOptions,
        GetInboundEmailRaw, InboundAttachment, InboundAttachmentId, InboundEmail,
        InboundEmailHtmlFormat, InboundEmailId, ListInboundEmailsOptions,
    };
    pub use super::security_checks::types::{
        RecheckSecurityChecksResponse, SecurityCheck, SecurityCheckFinding, SecurityCheckId,
        SecurityCheckSeverity, SecurityCheckStatus,
    };
    pub use super::segments::types::{
        CreateSegmentResponse, Segment, SegmentId, UpdateSegmentResponse,
    };
    pub use super::suppressions::types::{
        AddSuppressionOptions, AddSuppressionResponse, BatchAddSuppressionOptions,
        BatchAddSuppressionResponse, BatchRemoveSuppressionOptions,
        BatchRemoveSuppressionsResponse, EmailsSpecified, IdsSpecified, NotSpecified,
        RemoveSuppressionResponse, Suppression, SuppressionId, SuppressionOrigin,
    };
    pub use super::templates::types::{
        CreateTemplateOptions, CreateTemplateResponse, DeleteTemplateResponse,
        DuplicateTemplateResponse, PublishTemplateResponse, Template, TemplateEvent, TemplateId,
        UpdateTemplateOptions, UpdateTemplateResponse, Variable, VariableType,
    };
    pub use super::topics::types::{
        CreateTopicOptions, CreateTopicResponse, DeleteTopicResponse, SubscriptionType, Topic,
        TopicId, TopicVisibility, UpdateTopicOptions, UpdateTopicResponse,
    };
    pub use super::usage::types::{
        AiCreditsUsage, AutomationRunsUsage, BroadcastsUsage, ContactsUsage, DomainsUsage,
        EmailUsagePeriod, EmailsUsage, SegmentsUsage, Usage, UsageRateLimit,
    };
    pub use super::webhooks::types::{
        CreateWebhookOptions, CreateWebhookResponse, DeleteWebhookResponse,
        ReplayWebhookEventResponse, RotateWebhookSigningSecretResponse, UpdateWebhookOptions,
        UpdateWebhookResponse, Webhook, WebhookEvent, WebhookEventAttempt, WebhookEventAttemptId,
        WebhookEventAttemptListResponse, WebhookEventDetails, WebhookEventId,
        WebhookEventListResponse, WebhookEventStatus, WebhookId, WebhookStatus,
    };
}

/// Error type for operations of a [`Resend`] client.
///
/// <https://resend.com/docs/api-reference/errors>
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Errors that may occur during the processing an HTTP request.
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),

    /// Errors returned by a `reqwest-middleware` executor.
    #[cfg(all(feature = "reqwest-middleware", not(feature = "blocking")))]
    #[error("http middleware error: {0}")]
    Middleware(#[from] reqwest_middleware::Error),

    /// Errors returned by the Resend API.
    #[error("resend error: {error}")]
    Resend {
        /// The HTTP status code of the response.
        status: u16,
        /// The parsed error returned by the API.
        #[source]
        error: types::ErrorResponse,
    },

    /// Errors that may occur during the parsing of an API response.
    ///
    /// When this comes from a non-2xx HTTP response, `status` is the HTTP status and `message`
    /// is the raw response body.
    #[error("Failed to parse Resend API response. Received: \n{message}")]
    Parse {
        /// The HTTP status of the response, when this came from an HTTP response.
        status: Option<u16>,
        /// The raw response body, or the text that failed to parse.
        message: String,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },

    /// Other more generic errors
    #[error("{0}")]
    Other(String),

    /// Detailed rate limit error. For the old error variant see
    /// [`types::ErrorKind::RateLimitExceeded`].
    #[error("Too many requests. Limit is {ratelimit_limit:?} per {ratelimit_reset:?} seconds.")]
    RateLimit {
        /// The raw response body.
        body: String,
        ratelimit_limit: Option<u64>,
        ratelimit_remaining: Option<u64>,
        ratelimit_reset: Option<u64>,
    },
}

impl From<types::ErrorResponse> for Error {
    fn from(error: types::ErrorResponse) -> Self {
        Self::Resend {
            status: error.status_code,
            error,
        }
    }
}

impl Error {
    /// Returns the HTTP status code of the response that caused this error, if any.
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Resend { status, .. } => Some(*status),
            Self::RateLimit { .. } => Some(429),
            Self::Parse { status, .. } => *status,
            Self::Http(error) => error.status().map(|status| status.as_u16()),
            #[cfg(all(feature = "reqwest-middleware", not(feature = "blocking")))]
            Self::Middleware(error) => error.status().map(|status| status.as_u16()),
            Self::Other(_) => None,
        }
    }

    /// Returns the raw response body for rate limit errors and for non-2xx responses whose body
    /// could not be parsed into an [`types::ErrorResponse`].
    ///
    /// Parsed API errors (other than rate limits) are available through [`Error::Resend`].
    #[must_use]
    pub fn raw_body(&self) -> Option<&str> {
        match self {
            Self::RateLimit { body, .. } => Some(body),
            Self::Parse {
                status: Some(_),
                message,
                ..
            } => Some(message),
            _ => None,
        }
    }
}

macro_rules! define_id_type {
    ($name:ident) => {
        /// Unique identifier.
        #[derive(Debug, Clone, serde::Deserialize, serde::Serialize, PartialEq, Eq)]
        pub struct $name(ecow::EcoString);

        impl $name {
            #[inline]
            #[must_use]
            #[doc = concat!("Creates a new [`", stringify!($name), "`].")]
            pub fn new(id: &str) -> Self {
                Self(ecow::EcoString::from(id))
            }
        }

        impl std::ops::Deref for $name {
            type Target = str;

            #[inline]
            fn deref(&self) -> &Self::Target {
                self.as_ref()
            }
        }

        impl AsRef<str> for $name {
            #[inline]
            fn as_ref(&self) -> &str {
                self.0.as_str()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }
    };
}

pub(crate) use define_id_type;

/// Specialized [`Result`] type for an [`Error`].
///
/// [`Result`]: std::result::Result
pub type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
mod test {
    use std::sync::LazyLock;

    use crate::{Error, Resend};

    #[allow(dead_code, clippy::redundant_pub_crate)]
    pub(crate) struct LocatedError<E: std::error::Error + 'static> {
        inner: E,
        location: &'static std::panic::Location<'static>,
    }

    impl From<Error> for LocatedError<Error> {
        #[track_caller]
        fn from(value: Error) -> Self {
            Self {
                inner: value,
                location: std::panic::Location::caller(),
            }
        }
    }

    impl<T: std::error::Error + 'static> std::fmt::Debug for LocatedError<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(
                f,
                "{}:{}:{}\n{:?}",
                self.location.file(),
                self.location.line(),
                self.location.column(),
                self.inner
            )
        }
    }

    #[allow(clippy::redundant_pub_crate)]
    pub(crate) type DebugResult<T, E = LocatedError<Error>> = Result<T, E>;

    #[allow(clippy::redundant_pub_crate)]
    /// Use this client in all tests to ensure rate limits are respected.
    ///
    /// Instantiate with:
    /// ```
    /// let resend = &*CLIENT;
    /// ```
    pub(crate) static CLIENT: LazyLock<Resend> = LazyLock::new(Resend::default);

    // <https://stackoverflow.com/a/77859502/12756474>
    #[allow(dead_code, clippy::redundant_pub_crate)]
    pub(crate) async fn retry<O, E, F>(
        mut f: F,
        retries: i32,
        interval: std::time::Duration,
    ) -> Result<O, E>
    where
        F: AsyncFnMut() -> Result<O, E>,
    {
        let mut count = 0;
        loop {
            match f().await {
                Ok(output) => break Ok(output),
                Err(e) => {
                    println!("try {count} failed");
                    count += 1;
                    if count == retries {
                        return Err(e);
                    }
                    tokio::time::sleep(interval).await;
                }
            }
        }
    }
}
