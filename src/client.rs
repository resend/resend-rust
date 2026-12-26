use std::sync::Arc;
use std::{env, fmt};

#[cfg(not(feature = "blocking"))]
use reqwest::Client as ReqwestClient;
#[cfg(feature = "blocking")]
use reqwest::blocking::Client as ReqwestClient;

use crate::{
    batch::BatchSvc,
    config::Config,
    events::EventsSvc,
    inboxes::InboxesSvc,
    logs::LogsSvc,
    oauth::OAuthSvc,
    services::{AutomationsSvc, ReceivingSvc, SecurityChecksSvc, SuppressionsSvc},
    webhooks::WebhookSvc,
};
use crate::{
    services::{
        ApiKeysSvc, BroadcastsSvc, ContactsSvc, DomainsSvc, EmailsSvc, SegmentsSvc, TemplateSvc,
    },
    topics::TopicsSvc,
    usage::UsageSvc,
};

#[cfg(doc)]
use crate::ConfigBuilder;

/// The [Resend](https://resend.com) client.
#[must_use]
#[derive(Clone)]
pub struct Resend {
    /// `Resend` APIs for `/emails` endpoints.
    pub emails: EmailsSvc,
    /// `Resend` APIs for the batch `/emails` endpoints.
    pub batch: BatchSvc,
    /// `Resend` APIs for `/api-keys` endpoints.
    pub api_keys: ApiKeysSvc,
    /// `Resend` APIs for `/audiences` endpoints.
    pub segments: SegmentsSvc,
    /// `Resend` APIs for `/contacts` endpoints.
    pub contacts: ContactsSvc,
    /// `Resend` APIs for `/domains` endpoints.
    pub domains: DomainsSvc,
    /// `Resend` APIs for `/broadcasts` endpoints.
    pub broadcasts: BroadcastsSvc,
    /// `Resend` APIs for `/templates` endpoints.
    pub templates: TemplateSvc,
    /// `Resend` APIs for `/topics` endpoints.
    pub topics: TopicsSvc,
    /// `Resend` APIs for `/emails/receiving` endpoints.
    pub receiving: ReceivingSvc,
    /// `Resend` APIs for `/webhooks` endpoints.
    pub webhooks: WebhookSvc,
    /// `Resend` APIs for `/logs` endpoints.
    pub logs: LogsSvc,
    /// `Resend` APIs for `/automations` endpoints.
    pub automations: AutomationsSvc,
    /// `Resend` APIs for `/events` endpoints.
    pub events: EventsSvc,
    /// `Resend` APIs for `/oauth` endpoints.
    pub oauth: OAuthSvc,
    /// `Resend` APIs for `/security-checks` endpoints.
    pub security_checks: SecurityChecksSvc,
    /// `Resend` APIs for `/suppressions` endpoints.
    pub suppressions: SuppressionsSvc,
    /// `Resend` APIs for `/usage` endpoints.
    pub usage: UsageSvc,
    /// `Resend` APIs for `/inboxes` endpoints.
    pub inboxes: InboxesSvc,
}

impl Resend {
    /// Creates a new [`Resend`] client.
    ///
    /// ### Panics
    ///
    /// - Panics if the environment variable `RESEND_BASE_URL` is set but is not a valid `URL`.
    ///
    /// [`Resend`]: https://resend.com
    pub fn new(api_key: &str) -> Self {
        Self::with_client(api_key, ReqwestClient::default())
    }

    /// Creates a new [`Resend`] client with a provided [`reqwest::Client`].
    ///
    /// ### Panics
    ///
    /// - Panics if the environment variable `RESEND_BASE_URL` is set but is not a valid `URL`.
    ///
    /// [`Resend`]: https://resend.com
    /// [`reqwest::Client`]: ReqwestClient
    pub fn with_client(api_key: &str, client: ReqwestClient) -> Self {
        let config = Config::new(api_key.to_owned(), client, None);
        Self::with_config(config)
    }

    /// Creates a new [`Resend`] client with a provided [`Config`].
    ///
    /// Use [`ConfigBuilder::new`] to construct a [`Config`] instance.
    ///
    /// ### Panics
    ///
    /// -   Panics if the base url has not been set with [`ConfigBuilder::base_url`]
    ///     and the environment variable `RESEND_BASE_URL` _is_ set but is not a valid `URL`.
    ///
    /// [`Resend`]: https://resend.com
    /// [`reqwest::Client`]: ReqwestClient
    pub fn with_config(config: Config) -> Self {
        let inner = Arc::new(config);
        Self {
            api_keys: ApiKeysSvc(Arc::clone(&inner)),
            segments: SegmentsSvc(Arc::clone(&inner)),
            contacts: ContactsSvc(Arc::clone(&inner)),
            domains: DomainsSvc(Arc::clone(&inner)),
            emails: EmailsSvc(Arc::clone(&inner)),
            batch: BatchSvc(Arc::clone(&inner)),
            broadcasts: BroadcastsSvc(Arc::clone(&inner)),
            templates: TemplateSvc(Arc::clone(&inner)),
            topics: TopicsSvc(Arc::clone(&inner)),
            receiving: ReceivingSvc(Arc::clone(&inner)),
            webhooks: WebhookSvc(Arc::clone(&inner)),
            logs: LogsSvc(Arc::clone(&inner)),
            automations: AutomationsSvc(Arc::clone(&inner)),
            events: EventsSvc(Arc::clone(&inner)),
            oauth: OAuthSvc(Arc::clone(&inner)),
            security_checks: SecurityChecksSvc(Arc::clone(&inner)),
            suppressions: SuppressionsSvc(Arc::clone(&inner)),
            usage: UsageSvc(Arc::clone(&inner)),
            inboxes: InboxesSvc(inner),
        }
    }

    /// Returns the reference to the used `User-Agent` header value.
    #[inline]
    #[must_use]
    pub fn user_agent(&self) -> &str {
        self.config().user_agent.as_str()
    }

    /// Returns the reference to the provided `API key`.
    #[inline]
    #[must_use]
    pub fn api_key(&self) -> &str {
        self.config().api_key.as_ref()
    }

    /// Returns the reference to the used `base URL`.
    ///
    /// ### Notes
    ///
    /// Use the `RESEND_BASE_URL` environment variable to override.
    #[inline]
    #[must_use]
    pub fn base_url(&self) -> &str {
        self.config().base_url.as_str()
    }

    /// Returns the underlying [`reqwest::Client`].
    ///
    /// [`reqwest::Client`]: ReqwestClient
    #[inline]
    #[must_use]
    pub fn client(&self) -> ReqwestClient {
        self.config().client.clone()
    }

    /// Returns the reference to the inner [`Config`].
    #[inline]
    fn config(&self) -> &Config {
        &self.emails.0
    }

    /// Send a raw request to any API endpoint and get back a [`serde_json::Value`].
    /// Useful as a fallback when parsing fails.
    ///
    /// ## Example
    ///
    /// ```rust
    /// use resend_rs::Resend;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///   // Reads RESEND_API_KEY from the environment
    ///   let resend = Resend::default();
    ///
    ///   let query = resend_rs::json!({
    ///       "limit": 10,
    ///   });
    ///
    ///   let raw_response = resend
    ///     .send_raw(
    ///       resend_rs::Method::GET,
    ///       "/emails",
    ///       Some(query),
    ///       None::<()>, // The turbofish is needed because of the `impl`
    ///       None,
    ///     )
    ///     .await
    ///     .unwrap();
    ///
    ///   assert!(raw_response.get("data").is_some());
    ///   let data = raw_response.get("data").and_then(|v| v.as_array()).unwrap();
    ///   assert!(!data.is_empty());
    /// }
    /// ```
    #[maybe_async::maybe_async]
    pub async fn send_raw(
        &self,
        method: reqwest::Method,
        path: &str,
        query: Option<impl serde::Serialize>,
        body: Option<impl serde::Serialize>,
        headers: Option<reqwest::header::HeaderMap>,
    ) -> crate::Result<serde_json::Value> {
        let mut request = self.config().build(method, path);

        if let Some(q) = query {
            request = request.query(&q);
        }

        if let Some(h) = headers {
            request = request.headers(h);
        }

        if let Some(b) = body {
            request = request.json(&b);
        }

        let response = self.config().send(request).await?;
        let value = response.json::<serde_json::Value>().await?;

        Ok(value)
    }
}

impl Default for Resend {
    /// Creates a new [`Resend`] client from the `RESEND_API_KEY` environment variable.
    ///
    /// ### Panics
    ///
    /// - Panics if `RESEND_API_KEY` is missing or isn't valid Unicode.
    /// - Panics if the environment variable `RESEND_BASE_URL` is set but is not a valid `URL`.
    fn default() -> Self {
        match env::var("RESEND_API_KEY") {
            Ok(api_key) => Self::new(&api_key),
            Err(env::VarError::NotPresent) => {
                panic!(
                    "Set the RESEND_API_KEY environment variable before calling Resend::default()"
                )
            }
            Err(env::VarError::NotUnicode(_)) => panic!("RESEND_API_KEY must be valid Unicode"),
        }
    }
}

impl fmt::Debug for Resend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.emails, f)
    }
}
