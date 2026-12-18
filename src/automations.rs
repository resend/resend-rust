use std::sync::Arc;

use reqwest::Method;

use crate::{
    Config, Result,
    list_opts::{ListOptions, ListResponse},
    types::{
        Automation, AutomationMinimal, AutomationRun, CancelAutomationRunResponse,
        CreateAutomationOptions, CreateAutomationResponse, DeleteAutomationResponse,
        DuplicateAutomationResponse, RetryAutomationRunResponse, StopAutomationOptions,
        StopAutomationResponse, UpdateAutomationOptions, UpdateAutomationResponse,
    },
};

/// `Resend` APIs for `/automations` endpoints.
#[derive(Clone, Debug)]
pub struct AutomationsSvc(pub(crate) Arc<Config>);

impl AutomationsSvc {
    /// Create a new automation to automate email sequences.
    ///
    /// <https://resend.com/docs/api-reference/automations/create-automation>
    #[maybe_async::maybe_async]
    pub async fn create(
        &self,
        automation: CreateAutomationOptions,
    ) -> Result<CreateAutomationResponse> {
        let request = self.0.build(Method::POST, "/automations");
        let response = self.0.send(request.json(&automation)).await?;
        let content = response.json::<CreateAutomationResponse>().await?;

        Ok(content)
    }

    /// Update an existing automation.
    ///
    /// <https://resend.com/docs/api-reference/automations/update-automation>
    #[maybe_async::maybe_async]
    pub async fn update(
        &self,
        automation_id: &str,
        update: UpdateAutomationOptions,
    ) -> Result<UpdateAutomationResponse> {
        let path = format!("/automations/{automation_id}");

        let request = self.0.build(Method::PATCH, &path);
        let response = self.0.send(request.json(&update)).await?;
        let content = response.json::<UpdateAutomationResponse>().await?;

        Ok(content)
    }

    /// Retrieve a single automation.
    ///
    /// <https://resend.com/docs/api-reference/automations/get-automation>
    #[maybe_async::maybe_async]
    pub async fn get(&self, automation_id: &str) -> Result<Automation> {
        let path = format!("/automations/{automation_id}");

        let request = self.0.build(Method::GET, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<Automation>().await?;

        Ok(content)
    }

    /// Retrieve a list of automations.
    ///
    /// <https://resend.com/docs/api-reference/automations/list-automations>
    #[maybe_async::maybe_async]
    pub async fn list<T>(
        &self,
        list_opts: ListOptions<T>,
    ) -> Result<ListResponse<AutomationMinimal>> {
        let request = self.0.build(Method::GET, "/automations").query(&list_opts);
        let response = self.0.send(request).await?;
        let content = response.json::<ListResponse<AutomationMinimal>>().await?;

        Ok(content)
    }

    /// Stop a running automation.
    ///
    /// <https://resend.com/docs/api-reference/automations/stop-automation>
    #[maybe_async::maybe_async]
    pub async fn stop(&self, automation_id: &str) -> Result<StopAutomationResponse> {
        self.stop_with_options(automation_id, StopAutomationOptions::default())
            .await
    }

    /// Stop a running automation with options.
    ///
    /// Use [`StopAutomationOptions::with_drain`] to let runs in progress finish instead of
    /// cancelling them.
    ///
    /// <https://resend.com/docs/api-reference/automations/stop-automation>
    #[maybe_async::maybe_async]
    pub async fn stop_with_options(
        &self,
        automation_id: &str,
        options: StopAutomationOptions,
    ) -> Result<StopAutomationResponse> {
        let path = format!("/automations/{automation_id}/stop");

        let mut request = self.0.build(Method::POST, &path);
        if options.has_body() {
            request = request.json(&options);
        }
        let response = self.0.send(request).await?;
        let content = response.json::<StopAutomationResponse>().await?;

        Ok(content)
    }

    /// Duplicate an existing automation.
    ///
    /// <https://resend.com/docs/api-reference/automations/duplicate-automation>
    #[maybe_async::maybe_async]
    pub async fn duplicate(&self, automation_id: &str) -> Result<DuplicateAutomationResponse> {
        let path = format!("/automations/{automation_id}/duplicate");

        let request = self.0.build(Method::POST, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<DuplicateAutomationResponse>().await?;

        Ok(content)
    }

    /// Remove an existing automation.
    ///
    /// <https://resend.com/docs/api-reference/automations/delete-automation>
    #[maybe_async::maybe_async]
    pub async fn delete(&self, automation_id: &str) -> Result<DeleteAutomationResponse> {
        let path = format!("/automations/{automation_id}");

        let request = self.0.build(Method::DELETE, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<DeleteAutomationResponse>().await?;

        Ok(content)
    }

    /// Retrieve a list of automation runs.
    ///
    /// <https://resend.com/docs/api-reference/automations/list-automation-runs>
    #[maybe_async::maybe_async]
    pub async fn list_runs<T>(
        &self,
        automation_id: &str,
        status_filter: Option<String>,
        list_opts: ListOptions<T>,
    ) -> Result<ListResponse<AutomationRun>> {
        let path = format!("/automations/{automation_id}/runs");

        let request = self
            .0
            .build(Method::GET, &path)
            .query(&list_opts)
            .query(&[("status", status_filter)]);
        let response = self.0.send(request).await?;
        let content = response.json::<ListResponse<AutomationRun>>().await?;

        Ok(content)
    }

    /// Retrieve a single automation run.
    ///
    /// <https://resend.com/docs/api-reference/automations/get-automation-run>
    #[maybe_async::maybe_async]
    pub async fn get_run(&self, automation_id: &str, run_id: &str) -> Result<AutomationRun> {
        let path = format!("/automations/{automation_id}/runs/{run_id}");

        let request = self.0.build(Method::GET, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<AutomationRun>().await?;

        Ok(content)
    }

    /// Cancel a running or quota-exceeded automation run.
    ///
    /// <https://resend.com/docs/api-reference/automations/cancel-automation-run>
    #[maybe_async::maybe_async]
    pub async fn cancel_run(
        &self,
        automation_id: &str,
        run_id: &str,
    ) -> Result<CancelAutomationRunResponse> {
        let path = format!("/automations/{automation_id}/runs/{run_id}/cancel");

        let request = self.0.build(Method::POST, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<CancelAutomationRunResponse>().await?;

        Ok(content)
    }

    /// Retry a failed or quota-exceeded automation run.
    ///
    /// <https://resend.com/docs/api-reference/automations/retry-automation-run>
    #[maybe_async::maybe_async]
    pub async fn retry_run(
        &self,
        automation_id: &str,
        run_id: &str,
    ) -> Result<RetryAutomationRunResponse> {
        let path = format!("/automations/{automation_id}/runs/{run_id}/retry");

        let request = self.0.build(Method::POST, &path);
        let response = self.0.send(request).await?;
        let content = response.json::<RetryAutomationRunResponse>().await?;

        Ok(content)
    }
}

#[allow(unreachable_pub)]
pub mod types {
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    use crate::topics::types::SubscriptionType;

    crate::define_id_type!(AutomationId);
    crate::define_id_type!(AutomationRunId);

    #[must_use]
    #[derive(Debug, Clone, Serialize)]
    pub struct CreateAutomationOptions {
        pub name: String,
        pub status: AutomationStatus,
        pub steps: Vec<Step>,
        pub connections: Vec<Connection>,
    }

    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
    #[serde(rename_all = "snake_case")]
    pub enum AutomationStatus {
        Enabled,
        #[default]
        Disabled,
        /// The automation is being stopped and is finishing its in-progress runs.
        ///
        /// Only returned by the API, it cannot be used when creating or updating an automation.
        Draining,
        /// A status this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    pub enum Step {
        Trigger {
            key: String,
            config: TriggerStepConfig,
        },
        SendEmail {
            key: String,
            config: SendEmailStepConfig,
        },
        Delay {
            key: String,
            config: DelayStepConfig,
        },
        WaitForEvent {
            key: String,
            config: WaitForEventStepConfig,
        },
        Condition {
            key: String,
            config: Value,
        },
        ContactUpdate {
            key: String,
            config: Value,
        },
        ContactDelete {
            key: String,
            config: Value,
        },
        AddToSegment {
            key: String,
            config: AddToSegmentStepConfig,
        },
        SkipRepeats {
            key: String,
            config: SkipRepeatsStepConfig,
        },
        TopicUpdate {
            key: String,
            config: TopicUpdateStepConfig,
        },
        /// A step type this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TriggerStepConfig {
        pub event_name: String,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SendEmailStepConfig {
        pub template: AutomationTemplate,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub subject: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub from: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub reply_to: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub topic_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub variables: Option<Value>,
    }

    impl SendEmailStepConfig {
        #[inline]
        pub fn new(template: AutomationTemplate) -> Self {
            Self {
                template,
                subject: None,
                from: None,
                reply_to: None,
                topic_id: None,
                variables: None,
            }
        }

        #[inline]
        pub fn with_subject(mut self, subject: impl Into<String>) -> Self {
            self.subject = Some(subject.into());
            self
        }

        #[inline]
        pub fn with_from(mut self, from: impl Into<String>) -> Self {
            self.from = Some(from.into());
            self
        }

        #[inline]
        pub fn with_reply_to(mut self, reply_to: impl Into<String>) -> Self {
            self.reply_to = Some(reply_to.into());
            self
        }

        #[inline]
        pub fn with_topic_id(mut self, topic_id: impl Into<String>) -> Self {
            self.topic_id = Some(topic_id.into());
            self
        }

        #[inline]
        pub fn with_variables(mut self, variables: Value) -> Self {
            self.variables = Some(variables);
            self
        }
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
    pub struct AutomationTemplate {
        pub id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub variables: Option<Value>,
    }

    impl AutomationTemplate {
        #[inline]
        pub fn new(id: impl Into<String>) -> Self {
            Self {
                id: id.into(),
                variables: None,
            }
        }

        #[inline]
        pub fn with_variables(mut self, variables: Value) -> Self {
            self.variables = Some(variables);
            self
        }
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DelayStepConfig {
        pub duration: String,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WaitForEventStepConfig {
        pub event_name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub timeout: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub filter_rule: Option<Value>,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AddToSegmentStepConfig {
        pub segment_id: String,
    }

    /// Controls how often each contact may pass through a `skip_repeats` step. A run that
    /// reaches the step while the contact is still blocked ends as `skipped`.
    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(tag = "skip", rename_all = "snake_case")]
    pub enum SkipRepeatsStepConfig {
        /// Let the contact through once. The block lasts until the contact stops reaching the
        /// step for 180 days, and each blocked arrival renews it.
        Always,
        /// Let the contact through once per window.
        For {
            /// A human-readable duration between 1 hour and 90 days (e.g. `"7 days"`).
            duration: String,
        },
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    impl SkipRepeatsStepConfig {
        #[inline]
        pub const fn always() -> Self {
            Self::Always
        }

        #[inline]
        pub fn for_duration(duration: impl Into<String>) -> Self {
            Self::For {
                duration: duration.into(),
            }
        }
    }

    /// Sets the running contact's subscription for one topic.
    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TopicUpdateStepConfig {
        pub topic_id: String,
        pub subscription: SubscriptionType,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Connection {
        pub from: String,
        pub to: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub r#type: Option<ConnectionType>,
    }

    impl Connection {
        #[inline]
        pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
            Self {
                from: from.into(),
                to: to.into(),
                r#type: None,
            }
        }

        #[inline]
        pub fn with_type(mut self, r#type: ConnectionType) -> Self {
            self.r#type = Some(r#type);
            self
        }
    }

    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
    #[serde(rename_all = "snake_case")]
    pub enum ConnectionType {
        #[default]
        Default,
        ConditionMet,
        ConditionNotMet,
        Timeout,
        EventReceived,
        /// A value this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CreateAutomationResponse {
        pub id: AutomationId,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Automation {
        pub id: AutomationId,
        pub name: String,
        pub status: AutomationStatus,
        pub created_at: String,
        pub updated_at: Option<String>,
        pub steps: Vec<Step>,
        pub connections: Vec<Connection>,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AutomationMinimal {
        pub id: AutomationId,
        pub name: String,
        pub status: AutomationStatus,
        pub created_at: String,
        pub updated_at: Option<String>,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Default)]
    pub struct UpdateAutomationOptions {
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        status: Option<AutomationStatus>,
        #[serde(skip_serializing_if = "Option::is_none")]
        steps: Option<Vec<Step>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        connections: Option<Vec<Connection>>,
    }

    impl UpdateAutomationOptions {
        #[inline]
        pub fn new() -> Self {
            Self::default()
        }

        #[inline]
        pub fn with_name(mut self, name: &str) -> Self {
            self.name = Some(name.to_owned());
            self
        }

        #[inline]
        pub fn with_status(mut self, status: AutomationStatus) -> Self {
            self.status = Some(status);
            self
        }

        #[inline]
        pub fn with_steps(mut self, steps: Vec<Step>) -> Self {
            self.steps = Some(steps);
            self
        }

        #[inline]
        pub fn with_connections(mut self, connections: Vec<Connection>) -> Self {
            self.connections = Some(connections);
            self
        }
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UpdateAutomationResponse {
        pub id: AutomationId,
    }

    /// Options for stopping an automation, such as whether to drain runs in progress.
    #[must_use]
    #[derive(Debug, Clone, Copy, Serialize, Default, PartialEq, Eq)]
    pub struct StopAutomationOptions {
        #[serde(skip_serializing_if = "Option::is_none")]
        drain: Option<bool>,
    }

    impl StopAutomationOptions {
        pub fn new() -> Self {
            Self::default()
        }

        /// Let runs in progress finish instead of cancelling them. The automation becomes
        /// `draining` until its last run ends, then `disabled`.
        #[inline]
        pub const fn with_drain(mut self, drain: bool) -> Self {
            self.drain = Some(drain);
            self
        }

        pub(crate) const fn has_body(self) -> bool {
            self.drain.is_some()
        }
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StopAutomationResponse {
        pub id: AutomationId,
        pub status: AutomationStatus,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CancelAutomationRunResponse {
        pub id: AutomationRunId,
        pub status: AutomationRunStatus,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RetryAutomationRunResponse {
        pub id: AutomationRunId,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DuplicateAutomationResponse {
        pub id: AutomationId,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DeleteAutomationResponse {
        pub id: AutomationId,
        pub deleted: bool,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AutomationRun {
        pub id: AutomationRunId,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub started_at: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub completed_at: Option<String>,
        pub created_at: String,
        pub status: AutomationRunStatus,
        /// Present on failed and skipped runs.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub status_reason: Option<String>,
        /// The steps executed in this run. Empty for list items, which omit step details.
        #[serde(default)]
        pub steps: Vec<AutomationRunStep>,
    }

    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Copy, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum AutomationRunStatus {
        Running,
        Completed,
        Failed,
        Cancelled,
        QuotaExceeded,
        Skipped,
        /// A status this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }

    #[must_use]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AutomationRunStep {
        pub key: String,
        pub r#type: String,
        pub status: AutomationRunStepStatus,
        pub started_at: Option<String>,
        pub completed_at: Option<String>,
        pub output: Option<Value>,
        pub error: Option<Value>,
        pub created_at: String,
    }

    #[non_exhaustive]
    #[must_use]
    #[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "snake_case")]
    pub enum AutomationRunStepStatus {
        Pending,
        Running,
        Completed,
        Failed,
        Skipped,
        Waiting,
        /// A status this version of the SDK does not recognize.
        #[serde(other)]
        Unknown,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[allow(clippy::needless_return)]
mod test {
    use crate::{
        automations::types::{SendEmailStepConfig, TriggerStepConfig},
        types::{Automation, AutomationStatus, Connection, CreateAutomationOptions, Step},
    };

    #[cfg(not(feature = "blocking"))]
    use crate::{
        automations::types::DelayStepConfig,
        list_opts::ListOptions,
        test::{CLIENT, DebugResult},
        types::UpdateAutomationOptions,
    };

    #[test]
    fn serialize_create() {
        let tmp = CreateAutomationOptions {
            name: "Welcome series".to_owned(),
            status: AutomationStatus::Enabled,
            steps: vec![
                Step::Trigger {
                    key: "start".to_owned(),
                    config: TriggerStepConfig {
                        event_name: "user.created".to_owned(),
                    },
                },
                Step::SendEmail {
                    key: "welcome".to_owned(),
                    config: SendEmailStepConfig {
                        subject: None,
                        from: None,
                        reply_to: None,
                        topic_id: None,
                        variables: None,
                        template: crate::automations::types::AutomationTemplate {
                            id: "34a080c9-b17d-4187-ad80-5af20266e535".to_owned(),
                            variables: None,
                        },
                    },
                },
            ],
            connections: vec![Connection {
                from: "start".to_owned(),
                to: "welcome".to_owned(),
                r#type: None,
            }],
        };

        println!("{}", serde_json::to_string(&tmp).unwrap());
    }

    #[test]
    fn send_email_topic_id_round_trip() {
        let config = SendEmailStepConfig::new(crate::automations::types::AutomationTemplate {
            id: "34a080c9-b17d-4187-ad80-5af20266e535".to_owned(),
            variables: None,
        })
        .with_topic_id("b6d24b8e-af0b-4c3c-be0c-359bbd97381e");

        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(
            json.get("topic_id").and_then(|v| v.as_str()),
            Some("b6d24b8e-af0b-4c3c-be0c-359bbd97381e")
        );

        let parsed: SendEmailStepConfig = serde_json::from_value(json).unwrap();
        assert_eq!(
            parsed.topic_id.as_deref(),
            Some("b6d24b8e-af0b-4c3c-be0c-359bbd97381e")
        );

        let without = serde_json::to_value(SendEmailStepConfig::new(
            crate::automations::types::AutomationTemplate {
                id: "34a080c9-b17d-4187-ad80-5af20266e535".to_owned(),
                variables: None,
            },
        ))
        .unwrap();
        assert!(without.get("topic_id").is_none());
    }

    #[test]
    fn unset_optional_fields_are_not_serialized() {
        use crate::automations::types::{AutomationTemplate, WaitForEventStepConfig};

        let send_email = SendEmailStepConfig::new(AutomationTemplate::new("template-id"));
        assert_eq!(
            serde_json::to_value(send_email).unwrap(),
            serde_json::json!({ "template": { "id": "template-id" } })
        );

        let wait_for_event: WaitForEventStepConfig =
            serde_json::from_value(serde_json::json!({ "event_name": "user.created" })).unwrap();
        assert_eq!(
            serde_json::to_value(wait_for_event).unwrap(),
            serde_json::json!({ "event_name": "user.created" })
        );

        assert_eq!(
            serde_json::to_value(Connection::new("start", "welcome")).unwrap(),
            serde_json::json!({ "from": "start", "to": "welcome" })
        );
    }

    #[test]
    fn deserialize_get() {
        let tmp = r#"
          {
            "object": "automation",
            "id": "c9b16d4f-ba6c-4e2e-b044-6bf4404e57fd",
            "name": "Welcome series",
            "status": "disabled",
            "created_at": "2026-10-01 12:00:00.000000+00",
            "updated_at": "2026-10-01 12:00:00.000000+00",
            "steps": [
              {
                "key": "start",
                "type": "trigger",
                "config": { "event_name": "user.created" }
              },
              {
                "key": "welcome",
                "type": "send_email",
                "config": {
                  "template": { "id": "34a080c9-b17d-4187-ad80-5af20266e535" }
                }
              }
            ],
            "connections": [
              {
                "from": "start",
                "to": "welcome",
                "type": "default"
              }
            ]
          }"#;

        let _res = serde_json::from_str::<Automation>(tmp).unwrap();
    }

    #[test]
    fn deserialize_new_and_unknown_statuses() {
        use crate::automations::types::AutomationRunStatus;
        use crate::types::{AutomationMinimal, AutomationRun};

        let automation = r#"{
            "id": "c9b16d4f-ba6c-4e2e-b044-6bf4404e57fd",
            "name": "Welcome series",
            "status": "draining",
            "created_at": "2026-10-01 12:00:00.000000+00",
            "updated_at": null
        }"#;
        let res = serde_json::from_str::<AutomationMinimal>(automation).unwrap();
        assert!(matches!(res.status, AutomationStatus::Draining));

        let automation = automation.replace("draining", "some_future_status");
        let res = serde_json::from_str::<AutomationMinimal>(&automation).unwrap();
        assert!(matches!(res.status, AutomationStatus::Unknown));

        for (raw, expected) in [
            ("quota_exceeded", AutomationRunStatus::QuotaExceeded),
            ("skipped", AutomationRunStatus::Skipped),
            ("some_future_status", AutomationRunStatus::Unknown),
        ] {
            let run = format!(
                r#"{{
                  "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
                  "started_at": null,
                  "completed_at": null,
                  "created_at": "2026-10-01 12:00:00.000000+00",
                  "status": "{raw}",
                  "trigger": null
                }}"#
            );
            let _res = serde_json::from_str::<AutomationRun>(&run).unwrap();
            let status =
                serde_json::from_str::<AutomationRunStatus>(&format!("\"{raw}\"")).unwrap();
            assert_eq!(
                std::mem::discriminant(&status),
                std::mem::discriminant(&expected)
            );
        }
    }

    #[test]
    fn deserialize_run_with_steps() {
        use crate::types::{AutomationRun, AutomationRunStepStatus};

        let run: AutomationRun = serde_json::from_str(
            r#"{
              "object": "automation_run",
              "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
              "status": "failed",
              "status_reason": "missing_variable",
              "started_at": "2026-10-01 12:00:00.000000+00",
              "completed_at": "2026-10-01 12:00:05.000000+00",
              "created_at": "2026-10-01 12:00:00.000000+00",
              "steps": [
                {
                  "key": "trigger",
                  "type": "trigger",
                  "status": "completed",
                  "started_at": "2026-10-01 12:00:00.000000+00",
                  "completed_at": "2026-10-01 12:00:01.000000+00",
                  "output": null,
                  "error": null,
                  "created_at": "2026-10-01 12:00:00.000000+00"
                }
              ]
            }"#,
        )
        .unwrap();

        assert_eq!(run.status_reason.as_deref(), Some("missing_variable"));
        assert_eq!(run.steps.len(), 1);
        let step = run.steps.first().expect("step should be present");
        assert_eq!(step.key, "trigger");
        assert_eq!(step.r#type, "trigger");
        assert!(matches!(step.status, AutomationRunStepStatus::Completed));
    }

    #[test]
    fn skip_repeats_round_trip() {
        use crate::types::SkipRepeatsStepConfig;

        for (config, expected) in [
            (
                SkipRepeatsStepConfig::always(),
                serde_json::json!({ "skip": "always" }),
            ),
            (
                SkipRepeatsStepConfig::for_duration("30 days"),
                serde_json::json!({ "skip": "for", "duration": "30 days" }),
            ),
        ] {
            let step = Step::SkipRepeats {
                key: "once".to_owned(),
                config: config.clone(),
            };
            let json = serde_json::to_value(&step).unwrap();
            assert_eq!(
                json,
                serde_json::json!({ "type": "skip_repeats", "key": "once", "config": expected })
            );

            let parsed: Step = serde_json::from_value(json).unwrap();
            let Step::SkipRepeats {
                key,
                config: parsed,
            } = parsed
            else {
                panic!("expected a skip_repeats step, got {parsed:?}");
            };
            assert_eq!(key, "once");
            assert_eq!(parsed, config);
        }

        let unknown: SkipRepeatsStepConfig =
            serde_json::from_value(serde_json::json!({ "skip": "future_mode" })).unwrap();
        assert_eq!(unknown, SkipRepeatsStepConfig::Unknown);
    }

    #[test]
    fn deserialize_get_with_skip_repeats() {
        use crate::types::SkipRepeatsStepConfig;

        let tmp = r#"
          {
            "object": "automation",
            "id": "c9b16d4f-ba6c-4e2e-b044-6bf4404e57fd",
            "name": "Welcome",
            "status": "enabled",
            "created_at": "2026-10-01 12:00:00.000000+00",
            "updated_at": null,
            "steps": [
              { "key": "trigger", "type": "trigger", "config": { "event_name": "user.created" } },
              { "key": "once", "type": "skip_repeats", "config": { "skip": "for", "duration": "30 days" } },
              { "key": "welcome", "type": "send_email", "config": { "template": { "id": "tmpl_123" } } }
            ],
            "connections": [
              { "from": "trigger", "to": "once", "type": "default" },
              { "from": "once", "to": "welcome", "type": "default" }
            ]
          }"#;

        let res = serde_json::from_str::<Automation>(tmp).unwrap();
        assert!(matches!(
            res.steps.get(1),
            Some(Step::SkipRepeats { key, config: SkipRepeatsStepConfig::For { duration } })
                if key == "once" && duration == "30 days"
        ));
    }

    #[test]
    fn topic_update_round_trip() {
        use crate::automations::types::TopicUpdateStepConfig;
        use crate::types::SubscriptionType;

        for (subscription, expected) in [
            (SubscriptionType::OptIn, "opt_in"),
            (SubscriptionType::OptOut, "opt_out"),
        ] {
            let step = Step::TopicUpdate {
                key: "prefs".to_owned(),
                config: TopicUpdateStepConfig {
                    topic_id: "b6d24b8e-af0b-4c3c-be0c-359bbd97381e".to_owned(),
                    subscription,
                },
            };
            let json = serde_json::to_value(&step).unwrap();
            assert_eq!(
                json,
                serde_json::json!({
                    "type": "topic_update",
                    "key": "prefs",
                    "config": {
                        "topic_id": "b6d24b8e-af0b-4c3c-be0c-359bbd97381e",
                        "subscription": expected,
                    }
                })
            );

            let parsed: Step = serde_json::from_value(json).unwrap();
            assert!(matches!(
                &parsed,
                Step::TopicUpdate { key, config }
                    if key == "prefs"
                        && config.topic_id == "b6d24b8e-af0b-4c3c-be0c-359bbd97381e"
                        && config.subscription == subscription
            ));
        }

        assert!(
            serde_json::from_value::<TopicUpdateStepConfig>(serde_json::json!({
                "topic_id": "b6d24b8e-af0b-4c3c-be0c-359bbd97381e",
                "subscription": "subscribed"
            }))
            .is_err()
        );
    }

    #[test]
    fn serialize_stop_automation_options() {
        use crate::types::StopAutomationOptions;

        assert_eq!(
            serde_json::to_value(StopAutomationOptions::default()).unwrap(),
            serde_json::json!({})
        );
        assert_eq!(
            serde_json::to_value(StopAutomationOptions::new().with_drain(true)).unwrap(),
            serde_json::json!({ "drain": true })
        );
        assert_eq!(
            serde_json::to_value(StopAutomationOptions::new().with_drain(false)).unwrap(),
            serde_json::json!({ "drain": false })
        );
    }

    #[test]
    fn deserialize_run_action_responses() {
        use crate::automations::types::AutomationRunStatus;
        use crate::types::{CancelAutomationRunResponse, RetryAutomationRunResponse};

        let cancelled: CancelAutomationRunResponse = serde_json::from_str(
            r#"{
              "object": "automation_run",
              "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
              "status": "cancelled"
            }"#,
        )
        .unwrap();
        assert_eq!(
            cancelled.id.as_ref(),
            "a1b2c3d4-e5f6-7890-abcd-ef1234567890"
        );
        assert!(matches!(cancelled.status, AutomationRunStatus::Cancelled));

        let retried: RetryAutomationRunResponse = serde_json::from_str(
            r#"{
              "object": "automation_run",
              "id": "f7e6d5c4-b3a2-4190-8f7e-6d5c4b3a2190"
            }"#,
        )
        .unwrap();
        assert_eq!(retried.id.as_ref(), "f7e6d5c4-b3a2-4190-8f7e-6d5c4b3a2190");
    }

    #[test]
    fn deserialize_unknown_step() {
        let step: Step = serde_json::from_value(serde_json::json!({
            "type": "future_step",
            "key": "future",
            "config": {}
        }))
        .unwrap();
        assert!(matches!(step, Step::Unknown));
    }

    /// Serves one empty list response on a local port and returns the base url together with
    /// a handle that yields the request line the client sent.
    #[cfg(not(feature = "blocking"))]
    fn serve_empty_list() -> (String, std::thread::JoinHandle<String>) {
        use std::io::{BufRead, BufReader, Write};

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());

        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());

            let mut request_line = String::new();
            let _ = reader.read_line(&mut request_line).unwrap();
            let mut header = String::new();
            while reader.read_line(&mut header).unwrap() > 2 {
                header.clear();
            }

            let body = r#"{"object":"list","has_more":false,"data":[]}"#;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();

            request_line
        });

        (base_url, handle)
    }

    #[tokio::test]
    #[cfg(not(feature = "blocking"))]
    async fn list_runs_sends_status_filter() {
        for (status_filter, expected_path) in [
            (
                Some("completed".to_owned()),
                "/automations/auto_123/runs?status=completed ",
            ),
            (None, "/automations/auto_123/runs "),
        ] {
            let (base_url, handle) = serve_empty_list();
            let resend = crate::Resend::with_config(
                crate::Config::builder("re_test")
                    .base_url(base_url.parse().unwrap())
                    .build(),
            );

            let runs = resend
                .automations
                .list_runs("auto_123", status_filter, ListOptions::default())
                .await
                .unwrap();
            assert!(runs.data.is_empty());

            let request_line = handle.join().unwrap();
            assert!(
                request_line.starts_with(&format!("GET {expected_path}")),
                "unexpected request line: {request_line}"
            );
        }
    }

    #[tokio_shared_rt::test(shared = true)]
    #[serial_test::serial]
    #[cfg(not(feature = "blocking"))]
    async fn all() -> DebugResult<()> {
        let resend = &*CLIENT;

        // Create
        let opts = CreateAutomationOptions {
            name: "Welcome series".to_owned(),
            status: AutomationStatus::Enabled,
            steps: vec![
                Step::Trigger {
                    key: "trigger".to_owned(),
                    config: TriggerStepConfig {
                        event_name: "user.created".to_owned(),
                    },
                },
                Step::Delay {
                    key: "delay".to_owned(),
                    config: DelayStepConfig {
                        duration: "1 minute".to_owned(),
                    },
                },
            ],
            connections: vec![Connection::new("trigger", "delay")],
        };
        let automation = resend.automations.create(opts).await?;
        std::thread::sleep(std::time::Duration::from_secs(2));

        // Update
        let opts = UpdateAutomationOptions::new().with_status(AutomationStatus::Enabled);
        let automation = resend.automations.update(&automation.id, opts).await?;

        // Get
        let automation = resend.automations.get(&automation.id).await?;

        // List
        let automations = resend.automations.list(ListOptions::default()).await?;
        assert!(!automations.data.is_empty());

        // List Runs
        let runs = resend
            .automations
            .list_runs(&automation.id, None, ListOptions::default())
            .await?;
        assert!(runs.data.is_empty());

        // Duplicate
        let duplicated = resend.automations.duplicate(&automation.id).await?;
        std::thread::sleep(std::time::Duration::from_secs(2));
        let deleted = resend.automations.delete(&duplicated.id).await?;
        assert!(deleted.deleted);

        // Stop
        let automation = resend.automations.stop(&automation.id).await?;

        std::thread::sleep(std::time::Duration::from_secs(2));

        // Delete
        let automation = resend.automations.delete(&automation.id).await?;
        assert!(automation.deleted);

        Ok(())
    }

    #[tokio_shared_rt::test(shared = true)]
    #[serial_test::serial]
    #[cfg(not(feature = "blocking"))]
    async fn cancel_and_retry_run() -> DebugResult<()> {
        use crate::types::{
            AutomationRunStatus, ContactIdOrEmail, CreateContactOptions, CreateEventOptions,
            SendEventOptions, StopAutomationOptions,
        };

        let resend = &*CLIENT;
        let suffix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock is before the Unix epoch")
            .as_millis();
        let event_name = format!("resend_rust_automation_{suffix}");
        let contact_email = format!("resend-rust-{suffix}@gmail.com");

        let event = resend
            .events
            .create(CreateEventOptions {
                name: event_name.clone(),
                schema: serde_json::json!({ "plan": "string" }),
            })
            .await?;
        let event_id = event.id;
        let contact = resend
            .contacts
            .create(CreateContactOptions::new(&contact_email))
            .await?;
        let automation = resend
            .automations
            .create(CreateAutomationOptions {
                name: format!("resend-rust automation {suffix}"),
                status: AutomationStatus::Enabled,
                steps: vec![
                    Step::Trigger {
                        key: "trigger".to_owned(),
                        config: TriggerStepConfig {
                            event_name: event_name.clone(),
                        },
                    },
                    Step::Delay {
                        key: "delay".to_owned(),
                        config: DelayStepConfig {
                            duration: "1 hour".to_owned(),
                        },
                    },
                ],
                connections: vec![Connection::new("trigger", "delay")],
            })
            .await?;

        std::thread::sleep(std::time::Duration::from_secs(2));
        let _sent = resend
            .events
            .send(SendEventOptions {
                event: event_name,
                contact_id_or_email: ContactIdOrEmail::ContactId(contact.to_string()),
                payload: serde_json::json!({ "plan": "pro" }),
            })
            .await?;

        let mut run_id = None;
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let runs = resend
                .automations
                .list_runs(&automation.id, None, ListOptions::default())
                .await?;
            if let Some(run) = runs.data.into_iter().next() {
                run_id = Some(run.id.to_string());
                break;
            }
        }
        let run_id = run_id.expect("automation run was not created");

        let run = resend.automations.get_run(&automation.id, &run_id).await?;
        assert_eq!(run.id.as_ref(), run_id);
        assert!(!run.steps.is_empty(), "run details should include steps");

        let cancelled = resend
            .automations
            .cancel_run(&automation.id, &run_id)
            .await?;
        assert_eq!(cancelled.id.as_ref(), run_id);
        assert!(matches!(cancelled.status, AutomationRunStatus::Cancelled));

        // Cancelled runs cannot be retried; this still exercises the live retry endpoint and its
        // 422 error mapping. Successful retry response parsing is covered by unit tests.
        let retry = resend.automations.retry_run(&automation.id, &run_id).await;
        assert!(matches!(
            retry,
            Err(crate::Error::Resend { status: 422, .. })
        ));

        let stopped = resend
            .automations
            .stop_with_options(
                &automation.id,
                StopAutomationOptions::new().with_drain(true),
            )
            .await?;
        assert_eq!(stopped.id, automation.id);
        std::thread::sleep(std::time::Duration::from_secs(2));

        let deleted = resend.automations.delete(&automation.id).await?;
        assert!(deleted.deleted);
        let deleted = resend.contacts.delete(&contact).await?;
        assert!(deleted);
        let _deleted = resend.events.delete(&event_id).await?;

        Ok(())
    }
}
