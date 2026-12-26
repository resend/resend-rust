use std::sync::Arc;

use reqwest::Method;

use crate::{
    Config, Result,
    list_opts::ListResponse,
    types::{RecheckSecurityChecksResponse, SecurityCheck, SecurityCheckFinding},
};

/// `Resend` APIs for `/security-checks` endpoints.
#[derive(Clone, Debug)]
pub struct SecurityChecksSvc(pub(crate) Arc<Config>);

impl SecurityChecksSvc {
    /// Lists every security check, with the result of its latest run.
    ///
    /// <https://resend.com/docs/api-reference/security-checks/list-security-checks>
    #[maybe_async::maybe_async]
    pub async fn list(&self) -> Result<ListResponse<SecurityCheck>> {
        let request = self.0.build(Method::GET, "/security-checks");
        let response = self.0.send(request).await?;
        let content = response.json::<ListResponse<SecurityCheck>>().await?;

        Ok(content)
    }

    /// Retrieves a single security check, like [`SecurityCheckId::SDKS_UP_TO_DATE`].
    ///
    /// [`SecurityCheckId::SDKS_UP_TO_DATE`]: crate::types::SecurityCheckId::SDKS_UP_TO_DATE
    ///
    /// <https://resend.com/docs/api-reference/security-checks/retrieve-security-check>
    #[maybe_async::maybe_async]
    pub async fn get(&self, security_check_id: &str) -> Result<SecurityCheck> {
        let request = self
            .0
            .build_path(Method::GET, &["security-checks", security_check_id])?;
        let response = self.0.send(request).await?;
        let content = response.json::<SecurityCheck>().await?;

        Ok(content)
    }

    /// Retrieves the API keys, apps, or client versions that a security check flags.
    ///
    /// Up to 250 findings. [`SecurityCheck::finding_count`] is the full number.
    ///
    /// <https://resend.com/docs/api-reference/security-checks/list-security-check-findings>
    #[maybe_async::maybe_async]
    pub async fn list_findings(
        &self,
        security_check_id: &str,
    ) -> Result<ListResponse<SecurityCheckFinding>> {
        let request = self.0.build_path(
            Method::GET,
            &["security-checks", security_check_id, "findings"],
        )?;
        let response = self.0.send(request).await?;
        let content = response
            .json::<ListResponse<SecurityCheckFinding>>()
            .await?;

        Ok(content)
    }

    /// Requests a new run of every security check. No new run starts when a recheck was
    /// requested or finished in the last 15 seconds. Returns a rate limit error after 10
    /// rechecks in an hour or 50 in a day.
    ///
    /// <https://resend.com/docs/api-reference/security-checks/run-security-checks>
    #[maybe_async::maybe_async]
    pub async fn recheck(&self) -> Result<RecheckSecurityChecksResponse> {
        let request = self.0.build(Method::POST, "/security-checks/recheck");
        let response = self.0.send(request).await?;
        let content = response.json::<RecheckSecurityChecksResponse>().await?;

        Ok(content)
    }
}

#[allow(unreachable_pub)]
pub mod types {
    use serde::Deserialize;

    crate::define_id_type!(SecurityCheckId);

    impl SecurityCheckId {
        pub const TEAM_MFA_REQUIRED: &'static str = "team.mfa_required";
        pub const TEAM_OWNER_RATIO: &'static str = "team.owner_ratio";
        pub const MEMBERS_MFA_ENABLED: &'static str = "members.mfa_enabled";
        pub const MEMBERS_RECENTLY_SIGNED_IN: &'static str = "members.recently_signed_in";
        pub const API_KEYS_RECENTLY_USED: &'static str = "api_keys.recently_used";
        pub const API_KEYS_LEAST_PRIVILEGE: &'static str = "api_keys.least_privilege";
        pub const OAUTH_GRANTS_RECENTLY_USED: &'static str = "oauth_grants.recently_used";
        pub const SDKS_UP_TO_DATE: &'static str = "sdks.up_to_date";
    }

    /// One security check, with the result of its latest run.
    #[must_use]
    #[derive(Debug, Clone, Deserialize)]
    pub struct SecurityCheck {
        pub id: SecurityCheckId,
        pub severity: SecurityCheckSeverity,
        pub status: SecurityCheckStatus,
        pub name: String,
        pub description: String,
        pub criteria: String,
        pub dashboard_url: Option<String>,
        pub updated_at: Option<String>,
        pub status_changed_at: Option<String>,
        /// How many API keys, apps, client versions, or members the check flags. List the
        /// check's findings to see them. Members are only listed in the dashboard.
        pub finding_count: u32,
    }

    /// How much a security check counts toward the security score.
    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum SecurityCheckSeverity {
        High,
        Medium,
        Low,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unrecognized,
    }

    /// Outcome of the latest run of a security check.
    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum SecurityCheckStatus {
        Passed,
        Failed,
        /// The check has not run yet or could not reach a result, or the value is one this
        /// version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    /// One thing that makes a security check fail.
    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Deserialize)]
    #[serde(tag = "object", rename_all = "snake_case")]
    pub enum SecurityCheckFinding {
        ApiKey {
            id: String,
            name: String,
        },
        OauthGrant {
            id: String,
            name: String,
        },
        SdkVersion {
            /// The SDK and version, like `resend-node@3.2.0`.
            id: String,
            name: String,
            latest_version: Option<String>,
            api_key_names: Option<Vec<String>>,
            caller_count: Option<u32>,
        },
        /// A finding type this version of the SDK does not recognize.
        #[serde(other)]
        Unrecognized,
    }

    /// Response from requesting a recheck.
    #[must_use]
    #[derive(Debug, Clone, Deserialize)]
    pub struct RecheckSecurityChecksResponse {
        pub object: String,
    }
}

#[cfg(test)]
#[allow(clippy::needless_return)]
mod test {
    use crate::types::{
        SecurityCheck, SecurityCheckId, SecurityCheckSeverity, SecurityCheckStatus,
    };
    #[cfg(not(feature = "blocking"))]
    use crate::{
        list_opts::ListResponse,
        types::{ErrorKind, SecurityCheckFinding},
    };

    #[test]
    fn deserialize_security_check() {
        let json = r#"{
            "object": "security_check",
            "id": "sdks.up_to_date",
            "severity": "medium",
            "status": "failed",
            "name": "Resend client versions",
            "description": "Some requests use an old Resend SDK or CLI.",
            "criteria": "Every SDK and CLI version needs to be current.",
            "dashboard_url": "https://resend.com/settings/security",
            "updated_at": "2026-12-10 03:00:00+00",
            "status_changed_at": "2026-12-03 03:00:00+00",
            "finding_count": 3
        }"#;

        let check: SecurityCheck = serde_json::from_str(json).expect("security check deserializes");
        assert_eq!(&*check.id, SecurityCheckId::SDKS_UP_TO_DATE);
        assert_eq!(check.severity, SecurityCheckSeverity::Medium);
        assert_eq!(check.status, SecurityCheckStatus::Failed);
        assert_eq!(check.name, "Resend client versions");
        assert_eq!(check.updated_at.as_deref(), Some("2026-12-10 03:00:00+00"));
        assert_eq!(check.finding_count, 3);
    }

    #[test]
    fn deserialize_unknown_status() {
        let json = r#"{
            "object": "security_check",
            "id": "api_keys.least_privilege",
            "severity": "critical",
            "status": "unknown",
            "name": "API key permissions",
            "description": "This check hasn't run yet.",
            "criteria": "Every API key needs the least access it uses.",
            "dashboard_url": null,
            "updated_at": null,
            "status_changed_at": null,
            "finding_count": 0
        }"#;

        let check: SecurityCheck = serde_json::from_str(json).expect("security check deserializes");
        assert_eq!(check.status, SecurityCheckStatus::Unknown);
        assert_eq!(check.severity, SecurityCheckSeverity::Unrecognized);
        assert!(check.updated_at.is_none());
    }

    #[cfg(not(feature = "blocking"))]
    #[tokio::test]
    async fn get_rejects_invalid_path_segments() {
        let config = crate::Config::builder("re_test").rate_limit(None).build();
        let resend = crate::Resend::with_config(config);

        for id in [".", "..", ""] {
            let error = resend
                .security_checks
                .get(id)
                .await
                .expect_err("invalid path segments are rejected");

            assert!(
                matches!(error, crate::Error::Other(message) if message == "invalid path segment"),
                "id {id:?} should be rejected"
            );
        }
    }

    /// Lists the findings of `id` against a fake transport that checks the request and
    /// answers with `status` and `body`.
    #[cfg(not(feature = "blocking"))]
    async fn list_findings(
        id: &'static str,
        status: u16,
        body: &'static str,
    ) -> crate::Result<ListResponse<SecurityCheckFinding>> {
        let config = crate::Config::builder("re_test")
            .rate_limit(None)
            .request_executor(move |request: reqwest::Request| async move {
                assert_eq!(request.method(), reqwest::Method::GET);
                assert_eq!(
                    request.url().path(),
                    format!("/security-checks/{id}/findings")
                );
                assert_eq!(request.url().query(), None);

                let response = axum::http::Response::builder()
                    .status(status)
                    .body(body)
                    .expect("response is valid");
                Ok(response.into())
            })
            .build();

        crate::Resend::with_config(config)
            .security_checks
            .list_findings(id)
            .await
    }

    #[cfg(not(feature = "blocking"))]
    #[tokio::test]
    async fn list_findings_parses_api_keys() {
        let body = r#"{
            "object": "list",
            "has_more": false,
            "data": [
                { "object": "api_key", "id": "4f1c2b9e-0ce1-4ea6-ab68-afcd6dc2e794", "name": "ci-deploy" }
            ]
        }"#;

        let findings = list_findings(SecurityCheckId::API_KEYS_RECENTLY_USED, 200, body)
            .await
            .expect("list request succeeds");

        assert!(!findings.has_more);
        assert!(
            matches!(
                findings.data.as_slice(),
                [SecurityCheckFinding::ApiKey { id, name }]
                    if id == "4f1c2b9e-0ce1-4ea6-ab68-afcd6dc2e794" && name == "ci-deploy"
            ),
            "{findings:?}"
        );
    }

    #[cfg(not(feature = "blocking"))]
    #[tokio::test]
    async fn list_findings_parses_sdk_versions() {
        let body = r#"{
            "object": "list",
            "has_more": false,
            "data": [
                { "object": "sdk_version", "id": "resend-node@5.1.0", "name": "Node.js SDK 5.1.0",
                  "latest_version": "6.48.0", "api_key_names": ["billing-worker"], "caller_count": 1 },
                { "object": "sdk_version", "id": "resend-python@1.0.0", "name": "Python SDK 1.0.0",
                  "latest_version": null, "api_key_names": null, "caller_count": null },
                { "object": "webhook", "id": "x", "name": "y" }
            ]
        }"#;

        let findings = list_findings(SecurityCheckId::SDKS_UP_TO_DATE, 200, body)
            .await
            .expect("list request succeeds");

        assert!(
            matches!(
                findings.data.as_slice(),
                [
                    SecurityCheckFinding::SdkVersion {
                        id,
                        name,
                        latest_version: Some(latest_version),
                        api_key_names: Some(api_key_names),
                        caller_count: Some(1),
                    },
                    SecurityCheckFinding::SdkVersion {
                        latest_version: None,
                        api_key_names: None,
                        caller_count: None,
                        ..
                    },
                    SecurityCheckFinding::Unrecognized,
                ] if id == "resend-node@5.1.0"
                    && name == "Node.js SDK 5.1.0"
                    && latest_version == "6.48.0"
                    && *api_key_names == ["billing-worker"]
            ),
            "{findings:?}"
        );
    }

    #[cfg(not(feature = "blocking"))]
    #[tokio::test]
    async fn list_findings_of_a_member_check_is_forbidden() {
        let body = r#"{
            "statusCode": 403,
            "name": "validation_error",
            "message": "Member findings aren't available through the API. View them in the dashboard, at the check's dashboard_url."
        }"#;

        let error = list_findings(SecurityCheckId::MEMBERS_MFA_ENABLED, 403, body)
            .await
            .expect_err("member findings are not available");

        assert_eq!(error.status(), Some(403));
        match error {
            crate::Error::Resend { error, .. } => {
                assert_eq!(error.kind(), ErrorKind::ValidationError);
            }
            other => panic!("expected Error::Resend, got {other:?}"),
        }
    }
}
