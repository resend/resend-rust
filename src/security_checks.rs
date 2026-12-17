use std::sync::Arc;

use reqwest::Method;

use crate::{
    Config, Result,
    list_opts::ListResponse,
    types::{RecheckSecurityChecksResponse, SecurityCheck},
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
        let security_check_id = urlencoding::encode(security_check_id);
        let path = format!("/security-checks/{security_check_id}");

        let request = self.0.build(Method::GET, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<SecurityCheck>().await?;

        Ok(content)
    }

    /// Requests a new run of every security check. Returns a rate limit error when a
    /// recheck was requested or finished in the last 15 seconds.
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
        pub title: String,
        pub description: String,
        pub criteria: String,
        pub dashboard_url: Option<String>,
        pub evaluated_at: Option<String>,
        pub status_changed_at: Option<String>,
        /// Total number of findings, which can be larger than `findings.len()`.
        pub finding_count: u32,
        pub findings: Vec<SecurityCheckFinding>,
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
        SecurityCheck, SecurityCheckFinding, SecurityCheckId, SecurityCheckSeverity,
        SecurityCheckStatus,
    };

    #[test]
    fn deserialize_security_check() {
        let json = r#"{
            "object": "security_check",
            "id": "sdks.up_to_date",
            "severity": "medium",
            "status": "failed",
            "title": "Resend client versions",
            "description": "Some requests use an old Resend SDK or CLI.",
            "criteria": "Every SDK and CLI version needs to be current.",
            "dashboard_url": "https://resend.com/settings/security",
            "evaluated_at": "2026-12-10 03:00:00+00",
            "status_changed_at": "2026-12-03 03:00:00+00",
            "finding_count": 3,
            "findings": [
                { "object": "sdk_version", "id": "resend-node@3.2.0", "name": "resend-node 3.2.0",
                  "latest_version": "6.48.0", "api_key_names": ["ci-deploy"], "caller_count": 3 },
                { "object": "sdk_version", "id": "resend-python@1.0.0", "name": "resend-python 1.0.0",
                  "latest_version": null, "api_key_names": null, "caller_count": null },
                { "object": "webhook", "id": "x", "name": "y" }
            ]
        }"#;

        let check: SecurityCheck = serde_json::from_str(json).expect("security check deserializes");
        assert_eq!(&*check.id, SecurityCheckId::SDKS_UP_TO_DATE);
        assert_eq!(check.severity, SecurityCheckSeverity::Medium);
        assert_eq!(check.status, SecurityCheckStatus::Failed);

        let Some(SecurityCheckFinding::SdkVersion { caller_count, .. }) = check.findings.first()
        else {
            panic!("expected an sdk_version finding");
        };
        assert_eq!(*caller_count, Some(3));

        let Some(SecurityCheckFinding::SdkVersion { latest_version, .. }) = check.findings.get(1)
        else {
            panic!("expected an sdk_version finding");
        };
        assert_eq!(*latest_version, None);

        assert!(matches!(
            check.findings.get(2),
            Some(SecurityCheckFinding::Unrecognized)
        ));
    }

    #[test]
    fn deserialize_unknown_status() {
        let json = r#"{
            "object": "security_check",
            "id": "api_keys.least_privilege",
            "severity": "critical",
            "status": "unknown",
            "title": "API key permissions",
            "description": "This check hasn't run yet.",
            "criteria": "Every API key needs the least access it uses.",
            "dashboard_url": null,
            "evaluated_at": null,
            "status_changed_at": null,
            "finding_count": 0,
            "findings": []
        }"#;

        let check: SecurityCheck = serde_json::from_str(json).expect("security check deserializes");
        assert_eq!(check.status, SecurityCheckStatus::Unknown);
        assert_eq!(check.severity, SecurityCheckSeverity::Unrecognized);
        assert!(check.evaluated_at.is_none());
    }
}
