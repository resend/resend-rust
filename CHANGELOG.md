# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!--## Unreleased-->

## [0.43.0] - 2026-12-26

### Added

- `security_checks.list()`, `security_checks.get()`, `security_checks.list_findings()` and
  `security_checks.recheck()` for the security checks API. `SecurityCheckId` holds the known check
  IDs as constants.
- `DomainEventType::DomainClaimed` for `domain.claimed` webhook events.

### Fixed

- Path parameters are now percent-encoded as individual URL segments, and empty, `.`, or `..`
  segments are rejected, preventing path traversal from attacker-controlled identifiers while
  preserving valid dotted IDs, emails, and aliases.
- Domain records with `"record": "Receiving"`, as returned by the domains API, are now parsed as
  `DomainRecord::ReceivingRecord` instead of `DomainRecord::Unknown`.
- `domains.claim()`, `domains.get_claim()`, and `domains.verify_claim()` no longer fail to
  deserialize when `record.type` is `"TXT"`.

## [0.42.1] - 2026-12-17

### Added

- `Step::SkipRepeats` and `SkipRepeatsStepConfig` for the `skip_repeats` automation step, which
  lets each contact through once (`SkipRepeatsStepConfig::always()`, blocking repeats until the contact
  stops reaching the step for 180 days) or once per window
  (`SkipRepeatsStepConfig::for_duration("7 days")`).
- `Step::TopicUpdate` and `TopicUpdateStepConfig` for the `topic_update` automation step, which
  sets one topic subscription (`SubscriptionType::OptIn` or `SubscriptionType::OptOut`).
- `automations.cancel_run()`, `automations.retry_run()`, and `automations.stop_with_options()`
  with `StopAutomationOptions::new().with_drain(true)` for cancelling, retrying, or draining
  automation runs. `AutomationRun` fields are now public and include `status_reason` and `steps`;
  `AutomationRunStatus`, `AutomationRunStep`, and `AutomationRunStepStatus` are re-exported from
  `resend_rs::types`.

### Fixed

- `emails.get()` and `emails.list()` no longer fail to deserialize when `last_event` is `null`; it
  is reported as `EmailEvent::Unknown`.
- `templates.get()` and `templates.list()` no longer fail to deserialize when `updated_at` is
  `null`; `Template::updated_at` is then an empty string.
- `EmailTemplate::variables` is now omitted from request bodies when unset instead of being
  serialized as `null`.
- 429 responses for `daily_search_quota_exceeded` and `run_quota_exceeded` are now returned as
  `Error::Resend` instead of `Error::RateLimit`, so they are no longer retried.

## [0.42.0] - 2026-12-12

### Added

- `domains.get_connect_link()` for retrieving Domain Connect links that set up a domain's DNS
  records at its DNS provider. The new `GetDomainConnectLinkResponse`, `DomainConnectLink` and
  `DomainConnectLinkPurpose` types describe supported, unsupported and unknown results.

### Fixed

- Broadcast recipient responses now accept the capitalized `bounce_type` values returned by the
  API (`Permanent`, `Transient` and `Undetermined`). Lowercase values are still accepted, and
  `ListRecipientsOptions` continues to serialize the lowercase query filter values.
- `emails.get_attachment()`, `emails.list_attachments()`, `receiving.get_attachment()` and
  `receiving.list_attachments()` no longer fail to deserialize when `content_disposition` is `null`.
  `Attachment::content_disposition` is now `Option<ContentDisposition>`.
- Fetching a contact with a `number` property no longer fails to deserialize.
  `ContactPropertyResponse::value` is now a `serde_json::Value` instead of a `String` (breaking).

## [0.41.0] - 2026-12-07

### Added

- `Unknown` variants and fallbacks for API-value enums, so unrecognized statuses, event types,
  records, steps and other server values no longer fail deserialization. Unknown event classes are
  preserved in `Event::Unknown`.

### Fixed

- `webhooks.get()` and `webhooks.list()` no longer fail to deserialize when `events` is `null`;
  `Webhook::events` is empty in that case.
- `broadcasts.get()` and `broadcasts.list()` no longer fail to deserialize when `audience_id` is
  `null`. `Broadcast::audience_id` is now `Option<SegmentId>`, and the replacement
  `Broadcast::segment_id` is exposed as `Option<SegmentId>`.
- Unset optional fields of automation `send_email` and `wait_for_event` step configs and of
  connections are now omitted from request bodies instead of being sent as `null`.
- Unset optional contact fields (`CreateContactOptions::audience_id`,
  `CreateContactPropertyOptions::fallback_value`, `ContactPropertyChanges::fallback_value`, and
  template `Variable::fallback_value`) are now omitted from request bodies instead of being sent
  as `null`.
- `contacts.list_contact_segment` no longer includes a trailing slash in its request path.
- Contacts are now created through the current `POST /contacts` endpoint; `audience_id` is sent in
  the request body instead of using the deprecated `/audiences/{id}/contacts` path.
- Automation responses no longer fail to deserialize when `status` is `draining` or an
  unrecognized value, and automation runs accept the `quota_exceeded` and `skipped` statuses.
  `AutomationStatus` and `AutomationRunStatus` gained an `Unknown` variant for values this version
  of the SDK does not recognize, and `AutomationStatus` is now `#[non_exhaustive]`.

## [0.40.0] - 2026-12-05

### Added

- `SendEventOptions::with_idempotency_key`, sending an `Idempotency-Key` header with
  `EventsSvc::send` so retries don't start duplicate automation runs

### Changed

- `EventsSvc::send` now takes `impl Into<Idempotent<SendEventOptions>>` instead of
  `SendEventOptions`; passing a `SendEventOptions` still works
- API-value enums across events, domains, automations, metrics, broadcasts, suppressions,
  webhooks, contact imports and templates are now `#[non_exhaustive]`, so new values can be added
  without breaking exhaustive matches; downstream matches need a wildcard arm

### Fixed

- Domain responses no longer fail to deserialize when `status` is `temporary_failure` or an
  unrecognized value. Domain records also accept unrecognized `status` values as
  `DomainRecordStatus::Unknown`.
- `UpdateTopicOptions` now omits unset fields, instead of sending `"name": null` and failing
  partial topic updates with a 422

## [0.39.0] - 2026-12-01

### Added

- `ConfigBuilder::rate_limit`, allowing the async client's rate limiter to be configured per client
  or disabled with `None`
- `ListInboundEmailsOptions`, adding optional recipient (`to`) and date (`start_date`, `end_date`)
  filters to `ReceivingSvc::list`
- The documented bounce sub types to `BounceType` (`General`, `NoEmail`, `MailboxFull`,
  `MessageTooLarge`, `ContentRejected`, `AttachmentRejected`, `Undetermined`) and
  `BounceType::Unknown`, preventing other/new sub types from causing `email.bounced` parsing errors
- `RequestExecutor` and `ConfigBuilder::request_executor`, allowing requests to be executed through
  a custom transport for tracing, metrics, logging or tests
- The `reqwest-middleware` feature and `ConfigBuilder::middleware_client`, routing requests through
  a `reqwest_middleware::ClientWithMiddleware`, including its middleware chain and request
  initialisers (async only)

### Changed

- Attachment content (`ContentOrPath::Content`, from `CreateAttachment::from_content` and
  `CreateInboxDraftAttachment::new`) is now sent as a base64 string instead of a JSON array of
  numbers, so it takes about 1.33 bytes per byte of content instead of about 3.57
- `ReceivingSvc::list` now takes `ListInboundEmailsOptions` instead of `ListOptions`; it is a
  superset of `ListOptions`, so pagination calls only need the type changed

## [0.38.0] - 2026-11-23

### Added

- `domains::enable_forge`
- `EmailEvent::Unknown` preventing unknown/new events from causing parsing errors
- `EmailEvent::Suppressed`
- `Error::status` and `Error::raw_body`, exposing the HTTP status and raw response body of API
  errors

### Changed

- `domains::verify` now takes an `options: VerifyDomainOptions` argument.
- `Error` is now `#[non_exhaustive]`; `Error::Resend` carries the HTTP status,
  `Error::Parse` carries an optional HTTP `status`, and `Error::RateLimit` carries the raw
  response `body`.
- `InboundEmail::headers` now stores each header's values as a `Vec<String>`, so repeated headers
  keep their boundaries

### Fixed

- Errors from non-standard HTTP error bodies now keep their HTTP status, and non-quota 429
  responses keep their raw body. `Error::status` now reports the transport status for parsed API
  errors instead of relying on the body's `statusCode`.
- 429 responses for daily or monthly quota errors are returned as `Error::Resend` instead of
  `Error::RateLimit`.
- `InboundEmail` now accepts the nullable `bcc`, `cc`, `reply_to`, and `headers` shapes allowed by
  the API spec (`null` is treated as empty), and rejects address strings and header lists that the
  spec does not allow
- `events` and `templates` now do url encoding

## [0.37.0] - 2026-11-19

### Added

- `SendEmailStepConfig::topic_id`

### Fixed

- `send_with_retry_opts` (and the `retry!`/`retry_opts!` macros) no longer panic when `RetryOptions::jitter_range_ms` is
  an empty range such as `0..0`; an empty range now means no jitter
- `ReceivingSvc::forward` now returns an error when downloading the raw message fails (for example an HTTP 404 for an expired link) instead of forwarding the error body as the `.eml` attachment
- The async rate limiter now replenishes `RESEND_RATE_LIMIT` requests per 1,100 ms instead of one request per 1,100 ms after the initial burst

## [0.36.2] - 2026-11-17

### Fixed

- `retry!` and `retry_opts!` now resolve `RetryOptions` and `send_with_retry_opts` through `$crate`, so they compile in
  crates that have not imported them
- `ReceivingSvc::forward` without `passthrough` no longer drops the HTML body when both `text` and `html` are set

## [0.36.1] - 2026-11-13

### Fixed

- `send_with_retry_opts` (and the `retry!`/`retry_opts!` macros) no longer block the executor thread while waiting
  between retries, so other tasks keep running during a rate limit backoff

## [0.36.0] - 2026-11-13

### Fixed

- `ReceivingSvc::forward` with `passthrough` now keeps the real `Content-ID` value of attachments (it used the header name before), so `cid:` references in the HTML keep working
- Some disparities compared to the current node implementation
  - nested attachments are now forwarded correctly
  - forward with passthrough now reads the real `Content-ID` value instead of the header name, so `cid:` references
    resolve
  - The original text/html body is now parsed and re-sent, so the forwarded HTML keeps pointing at the forwarded
    attachments.

## [0.35.2] - 2026-11-05

### Fixed

- `AutomationsSvc::list_runs` now sends the status filter as the `status` query parameter, so a `Some` filter no longer fails with a request builder error

## [0.35.1] - 2026-10-31

### Added

- `CreateInboxDraftAttachment::from_path`

### Changed

- `CreateInboxDraftAttachment`:
  - `content_type` is optional

## [0.35.0] - 2026-10-18

### Added

- Inbox endpoints

### Fixed

- The content type set with `CreateAttachment::with_content_type` is now sent as `content_type` instead of `contentType`, so the API no longer ignores it

## [0.34.0] - 2026-10-01

### Added

- `contact.topics.updated` and `topic.*` webhook events

### Fixed

- A path in the base url (for example `https://proxy.example.com/resend`) is no longer dropped from requests

## [0.33.0] - 2026-09-28

### Added

- `segments::list_contacts`
- `usage` get endpoint

### Changed

- The `properties` field in `CreateContactOptions` and `ContactChanges` now accepts `serde_json::Value` instead of `String`
- `contacts::list` no longer requires an audience id

## [0.32.3] - 2026-09-12

### Added

- `broadcasts::duplicate`

## [0.32.2] - 2026-09-10

### Added

- `webhook::rotate_signing_secret`

## [0.32.1] - 2026-09-04

### Added

- `webhook::replay_event`

## [0.32.0] - 2026-08-28

- added `resend.send_raw`
- `SpfRecordType::CNAME`

## [0.31.1] - 2026-08-27

### Added

- support custom properties in `ContactChanges`
- `segments::rename`
- webhook event listing endpoints

## [0.31.0] - 2026-08-23

### Changed

- Updated and reworked the errors

## [0.30.3] - 2026-08-23

### Added

- `emails::metrics`
- `broadcasts::clicked_links`
- `broadcasts::recipients`

## [0.30.2] - 2026-08-20

### Added

- `update` API keys endpoint
- `emails` share endpoint

## [0.30.1] - 2026-08-20

### Added

- automations duplicate endpoint

## [0.30.0] - 2026-08-14

### Added

- added support for `SuppressionEvent`s
- `broadcasts::cancel` method
- `domain.open_tracking` and `domain.click_tracking` fields

### Changed

- `Contact` first and last name fields are now optional

## [0.29.0] - 2026-07-27

### Added

- add `message_id` to `Email` and webhook `EmailBody` types (https://github.com/resend/resend-rust/pull/77)
- `suppressions` endpoints

## [0.28.0] - 2026-07-05

### Added

- `list` and `revoke` oauth endpoints

### Changed

- `Log.id` is now a new `LogId` type instead of a `String`

## [0.27.0] - 2026-06-27

### Added

- add received_for to inbound email and received event types (https://github.com/resend/resend-rust/pull/74)

## [0.26.1] - 2026-06-18

### Added

- 3 new domain claim endpoints

## [0.26.0] - 2026-06-16

### Added

- `CreateContactOptions` now has methods for `properties`, `segments` and `topics` (https://github.com/resend/resend-rust/pull/69)
- `Contact` now has a `properties` field
- `EmailTemplate` now has a `with_variable` (and `with_variables`) method
- `CreateEmailBaseOptions.with_topic` (https://github.com/resend/resend-rust/pull/64)
- 3 contact import endpoints
- `ListOptions` now has a `with_other` method for adding custom key value pairs (such as `status: completed` for contact imports)

### Changed

- Made `Variable` fields public
- `receiving.get` now needs a `GetInboundEmailOptions` argument (using `GetInboundEmailOptions::default()` produces the same behavior as before)

## [0.25.1] - 2026-04-29

### Fixed

- Batch emails no longer ignore the Idempotency-Key header (https://github.com/resend/resend-rust/pull/54)

## [0.25.0] - 2026-04-20

### Added

- `Other` error variant
- `DomainRecordStatus`

### Changed

- the parse error variant went from `Parse(String)` to `Parse: {message: String, source: Option<Error>}`.
- some errors that used to be `::Parse` are now instead `::Other` (these were very odd edge cases though, chances are you didn't run into them)
- The following are now of type `DomainRecordStatus` instead of `DomainStatus`:
  - `DomainSpfRecord.status`
  - `DomainDkimRecord.status`
  - `ReceivingRecord.status`
  - `TrackingRecord.status`
  - `TrackingCaaRecord.status`
- `DomainStatus` has additional options: `NotStarted`, `PartiallyVerified`, `PartiallyFailed`

## [0.24.0] - 2026-04-16

### Added

- `TrackingRecord` and `TrackingCaaRecord` in `ProxyStatus`

## [0.23.0] - 2026-04-12

### Added

- some new domain fields
- logs endpoints
- automations endpoints
- events endpoints
- domains:
- added a couple of new fields

### Changed

- domains:
  - `domains.add` is now `domains.create`
  - domains.verify now returns `VerifyDomainResponse`

## [0.22.0] - 2026-03-31

### Added

- Lots of structs that previously only implemented `Deserialize` now also implement `Serialize`
- New `receiving::forward` endpoint for forwarding received emails
- `CreateEmailBaseOptions::with_attachments`
- `ContactBody.segment_ids`
- `ApiKey.last_used_at`

### Changed

- Fixed some typos in types
  - `AttatchmentId` -> `AttachmentId`
  - `Attachment.AttatchmentId` -> `Attachment.AttachmentId`
  - `InboundAttatchmentId` -> `InboundAttachmentId`
  - `InboundAttachment.InboundAttatchmentId` -> `InboundAttachment.InboundAttachmentId`
- `Attachment.content_disposition` is now a concrete type instead of a string
- `receiving::get_attachment` and `receiving::list_attachments` now return `Attachment` instead of
  `InboundAttachment`
- Fixed some `DomainStatus`es parsing incorrectly
- A bunch of updates to `EmailBody`, now fully up to spec
- Renamed the type fields of the following structs to `r#type` for consistency
  - `CreateContactPropertyOptions.ttype`
  - `ContactProperty.ttype`
  - `DomainSpfRecord.d_type`
  - `DomainDkimRecord.d_type`
  - `ReceivingRecord.d_type`
  - `Variable.ttype`
- Slightly simplified validation errors
  - `ValidationError403Email` and `ValidationError403Domain` have now been replaced with `ValidationError403`
    This was done because another 403 error was added for domains so the earlier distinction made no sense and
    was overly complex anyway.

## [0.21.1] - 2026-02-23

### Added

- Many fields that were previously private in `events` are now public

## [0.21.0] - 2026-02-03

### Changed

- The following fields from `InboundAttachment` are not `Option`s:
  - `filename`
  - `content_disposition`
  - `size`

## [0.20.0] - 2026-01-18

### Changed

- Renamed `ErrorKind::ValidationError403` -> `ErrorKind::ValidationError403Email`

### Added

- `ErrorKind::ValidationError403Domain`
- `EmailEventType::EmailSuppressed`, `EmailEventType::EmailScheduled`

### Fixed

- `ListResponse::is_empty` and `ListResponse::len` are no longer `const`
  (https://github.com/resend/resend-rust/pull/33/)

## [0.19.0] - 2025-10-29

### Added

- optional `text`, `html` fields in `Broadcast`.
- 7 new [Templates](https://resend.com/docs/api-reference/templates/) endpoints
- 5 new [Topics](https://resend.com/docs/api-reference/topics/) endpoints
  - and 2 new contact-topic endpoints
- 4 new [Inbound](https://resend.com/docs/dashboard/inbound/introduction#inbound-emails) endpoints
- 2 new [Email](https://resend.com/docs/api-reference/attachments/) endpoints
- 5 new [Webhook](https://resend.com/docs/api-reference/webhooks/list-webhooks) endpoints
- Added `email.received` and `email.failed` webhook event types
- 3 new contact-segment methods
- Added 5 new [contact properties](https://resend.com/docs/api-reference/contact-properties/) endpoints

### Changed

- renamed `Audiences` -> `Segments`
- renamed `Email.Attachment` -> `Email.CreateAttachment`
- renamed `ContactData` -> `CreateContactOptions`
- Contact methods no longer require an `audience_id`
  ```diff
  let contact = CreateContactOptions::new("steve.wozniak@gmail.com")
      .with_first_name("Steve")
      .with_last_name("Wozniak")
  +   .with_audience_id(&audience_id);
      .with_unsubscribed(false);
  -let _contact_id = resend.contacts.create(&audience_id, contact).await?;
  +let _contact_id = resend.contacts.create(contact).await?;
  ```
- Contact `get_*`, `update_*` and `delete_*` methods have been merged into `get`, `update` and  
  `delete`

## [0.18.0] - 2025-09-16

This is unfortunately going to break all `endpoint::list` calls due to backend changes. The good
news is that you can get more or less the old behavior by adding:

```diff
+use resend_rs::list_opts::ListOptions;

let _emails = resend
  .emails
  .list(
+    ListOptions::default()
  ).await?;
```

### Changed

- `Email.last_event` is now a strongly typed `EmailEvent` enum instead of a string.
- Generalized `types::ListEmailOpts` to `list_opts::ListOpts` so it can be used in other endpoints
- Generalized `types::ListEmailResponse` to `list_opts::ListResponse`, same as above^
- The following endpoints now take a `ListOptions` argument and return `ListResponse<T>`
  - `api_keys::list`
  - `audiences::list`
  - `broadcasts::list`
  - `contacts::list`
  - `domains::list`

### Removed

- `ListApiKeyResponse`
- `ListAudienceResponse`
- `ListBroadcastResponse`
- `ListContactResponse`
- `ListDomainResponse`

## [0.17.1] - 2025-09-03

### Fixed

- The resend backend renamed the header used by the `batch::send_with_batch_validation` method

## [0.17.0] - 2025-09-02

### Added

- `Vec<CreateEmailOptions>` now implements `Idempotent` (should've added this earlier, oops)
- Support for batch validation modes via `BatchSvc::send_with_batch_validation`
  (and `SendEmailBatchResponse`).
- New endpoint: `emails::list`

## [0.16.1] - 2025-08-08

### Added

- `Attachment::with_content_id`, will replace `Attachment::with_inline_content_id` in the next
  major release.

## [0.16.0] - 2025-08-08

### Added

- `Attachment::with_inline_content_id`
- `Client::with_config` allowing to create a `Resend` client with custom configuration
  (https://github.com/resend/resend-rust/pull/28)

### Changed

- `Attachment` fields were made private to avoid future breaking changes when new fields are added.
  Use the `Attachment` for setting the fields instead.
- `Tag` fields were also made private.

## [0.15.0] - 2025-05-09

### Added

- A bunch of `#[must_use]` and `#[inline]`.

### Changed

- Updated `ErrorKind` to match <https://resend.com/docs/api-reference/errors>
- Changed how `idempotency_key`s work;
  - `CreateEmailBaseOptions` no longer has an `idempotency_key` field, rather its
    `with_idempotency_key` method returns an instance of the new `Idempotent<T>` struct which
    is then consumed by methods that support it. Because the methods that support it (`send` for now)
    now take `Into<Idempotent<CreateEmailBaseOptions>>` and `CreateEmailBaseOptions` automatically
    implements that, existing code should _just_ work.

    In order for batch emails to work similarly, a new trait `idempotent::IdempotentTrait` was
    created. Importing that adds the `with_idempotency_key` to iterators of type
    `CreateEmailBaseOptions`. This was all done to fix the bug I mention later.
- `CreateDomainOptions::with_custom_return_path` now takes `Into<String>` so `&str` can also be
  used

### Removed

- `ErrorKind::InvalidToAddress`
- `ErrorKind::InvalidScope`
- removed already deprecated `contacts::get`, use `contacts::get_by_id` or `contacts::get_by_email`
  instead

### Fixed

- Sending batch emails now correctly take 1 idempotency key instead of one per email.

## [0.14.1] - 2025-04-29

### Added

- `CreateDomainOptions::with_custom_return_path`

## [0.14.0] - 2025-04-22

### Added

- `contacts::get_by_id` and `contacts::get_by_email`

### Changed

- Deprecated `contacts::get` in favor of `contacts::get_by_id` and `contacts::get_by_email`

### Removed

- Removed deprecated `contacts::update` function (use `contacts::update_by_id`/`contacts::update_by_email`)

## [0.13.0] - 2025-04-20

### Added

- `CreateEmailBaseOptions::with_idempotency_key`

### Changed

- Moved `SendEmailBatchResponse` from `email` to `batch` module
- Made `LocatedError`, `DebugResult` and `CLIENT` (all used for testing internals) private (they
  were accidentally public before, very unlikely they were used by anyone)

## [0.12.1] - 2025-03-26

### Added

- `broadcasts::update` and `UpdateBroadcastOptions`, `UpdateBroadcastResponse`

## [0.12.0] - 2025-02-25

### Added

- WASM support

## [0.11.2] - 2025-01-18

### Added

- `ErrorKind` now implements `PartialEq, Eq` (https://github.com/resend/resend-rust/pull/23)

## [0.11.1] - 2025-01-16

### Added

- `Contacts::update_by_id`, `Contacts::update_by_email`

### Changed

- `Contacts::update` has been deprecated in favor of the above methods. The ability to use emails
  instead of ids was just added to the Resend backend.

## [0.11.0] - 2025-01-13

### Added

- `BroadcastId::new`

### Changed

- Made the following methods require `&str` instead of their specific ID types. This was changed to
  make their usage a bit simpler from the user's perspective, after all, the ID types were meant to
  be more like hints that a string is of an id type, rather than having specific properties in the
  program itself. The ID types are still used in the return types for this reason and they are
  also all constructable in case you want to use them. All the ID types dereference to a string
  so `&IdType` is equivalent to a `&str` (you might need to make this change if you were
  using any ID types directly before).
  - `ApiKeys::delete`
  - `Audiences::delete`
  - `Broadcasts::get,delete`
  - `Domains::delete`
- `SendBroadcastOptions::new` is no longer `const`

## [0.10.0] - 2024-12-13

### Added

- `broadcasts` module
- `CreateEmailBaseOptions::with_reply_multiple`

### Changed

- Made `CreateEmailBaseOptions.reply_to` field private
- The following changes were made to ensure IDs are consumed upon deletion to avoid accidetally
  reusing them. Of course it is still possible to clone them if necessary.
  - `api_keys::delete` now takes `ApiKeyId` instead of `&str`
  - `audiences::delete` now takes `AudienceId` instead of `&str`
  - `domains::delete` now takes `DomainId` instead of `&str`

## [0.9.2] - 2024-11-29

### Added

- Added webhook support with the `events` module

## [0.9.1] - 2024-08-13

### Changed

- renamed `CreateEmailBaseOptions::with_scheduled` to `with_scheduled_at`
- renamed `emails::cancel_schedule` to `cancel`

## [0.9.0] - 2024-08-12

Yanked due to some method naming, use `0.9.1` instead.

### Added

- `email.scheduled_at` field (and `emails::with_scheduled` method for setting it)
- `emails::update` method
- `emails::cancel_schedule` method

### Changed

- The following structs had all their fields made private in order to prevent future breaking
  changes when new fields are added. Simply use the relevant builder methods instead.
  [GitHub issue](https://github.com/resend/resend-rust/issues/15).

  - `CreateEmailBaseOptions`
  - `ContactData`
  - `ContactChanges`
  - `CreateDomainOptions`
  - `DomainChanges`
  - `UpdateEmailOptions`

## [0.8.1] - 2024-07-11

### Changed

- `Email.text` is now optional

### Fixed

- The `cc`, `bcc` and `text` fields of the `Email` struct are nullable which broke deserialization.
  It now works as expected.

## [0.8.0] - 2024-07-05

### Added

- `rate_limit` module
- `Error::RateLimit`

## [0.7.0] - 2024-07-01

### Added

- `Attachment::with_content_type` method and `content_type` field
- `Error::Parse` variant

### Changed

- HTML server responses instead of proper JSON errors (which should mostly happen in outages)
  now have better error messages

## [0.6.0] - 2024-06-16

### Changed

- `RATE_LIMIT` to `RESEND_RATE_LIMIT` to avoid potential collisions with other libs

### Removed

- Outdated doc comment from `Client::user_agent`

## [0.5.2] - 2024-06-10

### Added

- `DomainChanges::with_tls` method
- docs for `Domain.Tls` enum options

## [0.5.1] - 2024-06-08

### Changed

- Moved Github URLs from `resend-rs` to `resend-rust` (no code changes)

## [0.5.0] - 2024-06-08

### Added

- `DomainChanges.tls`
- Rate limiting (default 9/s), configurable with `RATE_LIMIT` env variable (async only)

### Changed

- renamed `SendEmail` to `CreateEmailBaseOptions`
- renamed `email.retrieve` to `email.get`
- renamed `SendEmailResponse` to `CreateEmailResponse`
- renamed `ApiKeyData` to `CreateApiKeyOptions`
- renamed `domains.DomainData` to `CreateDomainOptions`
- `email.send` now returns a `CreateEmailResponse` instead of an `EmailId`
- `batch.send` now returns a `Vec<CreateEmailResponse>` instead of a `Vec<EmailId>`
- `audiences.create` now returns `CreateAudienceResponse` instead of `AudienceId`
- `contacts.update` now returns `UpdateContactResponse`
- `domains.update` now returns `UpdateDomainResponse`
- moved batch related stuff to a new module
- `email.send_batch` is now `batch.send`
- moved error stuff from `config` to their own `error` module
- removed `[...]Id` types from function arguments
- implemented `Deref<str>` for all `[...]Id` types
- `DomainRecord` has been converted to an enum for better/more detailed type handling
- `Domain.records` is now optional
- `Email.to` is now a vec
- `contacts.delete_by_email` and `contacts.delete_by_contact_id` now return the `deleted` boolean
- Renamed `Client` to `Resend`
- `Domain` no longer has the `dns_provider` field.
- `Domain.delete` now returns a `DeleteDomainResponse`
- `Email.Tag.value` is no longer an optional
- `Email.html` and `Email.reply_to` are now both optional

### Deleted

- removed ability to configure user agent via `RESEND_USER_AGENT` (this is no longer configuable)
- `email.with_value`, use the `new` constructor instead
- `impl<T: AsRef<str>> From<T> for Tag` is removed since Tag now also needs a value
- `ContactChanges.email` and `ContactChanges.with_email`

## [0.4.0] - 2024-05-01

`@martsokha` basically rewrote the entire repository 0_0
([pr](https://github.com/resend/resend-rust/pull/1))

The crate now supports the entire Resend API surface, check the
[docs](https://docs.rs/resend-rs/latest/resend_rs/) for examples.

## [0.3.0] - 2024-02-06

### Changed

- `Mail::new` now accepts a list of `to` addresses and thus supports sending an
  email to multiple recipients.

  ```rs
  // Before:
  let mail = Mail::new("from1", "to1", "subject1", "html1");

  // Now
  let mail = Mail::new("from1", &["to1"], "subject1", "html1");
  ```

## [0.2.0] - 2023-07-10

Disabled `reqwest`'s default features and enabled `rustls-tls`.

## [0.1.0] - 2023-07-10

Initial release.

<!--[0.42.1]: https://crates.io/crates/resend-rs/0.42.1-->

[0.42.0]: https://crates.io/crates/resend-rs/0.42.0
[0.41.0]: https://crates.io/crates/resend-rs/0.41.0
[0.40.0]: https://crates.io/crates/resend-rs/0.40.0
[0.39.0]: https://crates.io/crates/resend-rs/0.39.0
[0.38.0]: https://crates.io/crates/resend-rs/0.38.0
[0.37.0]: https://crates.io/crates/resend-rs/0.37.0
[0.36.2]: https://crates.io/crates/resend-rs/0.36.2
[0.36.1]: https://crates.io/crates/resend-rs/0.36.1
[0.36.0]: https://crates.io/crates/resend-rs/0.36.0
[0.35.3]: https://crates.io/crates/resend-rs/0.35.3
[0.35.2]: https://crates.io/crates/resend-rs/0.35.2
[0.35.1]: https://crates.io/crates/resend-rs/0.35.1
[0.35.0]: https://crates.io/crates/resend-rs/0.35.0
[0.34.0]: https://crates.io/crates/resend-rs/0.34.0
[0.33.0]: https://crates.io/crates/resend-rs/0.33.0
[0.32.3]: https://crates.io/crates/resend-rs/0.32.3
[0.32.2]: https://crates.io/crates/resend-rs/0.32.2
[0.32.1]: https://crates.io/crates/resend-rs/0.32.1
[0.32.0]: https://crates.io/crates/resend-rs/0.32.0
[0.31.1]: https://crates.io/crates/resend-rs/0.31.1
[0.31.0]: https://crates.io/crates/resend-rs/0.31.0
[0.30.3]: https://crates.io/crates/resend-rs/0.30.3
[0.30.2]: https://crates.io/crates/resend-rs/0.30.2
[0.30.1]: https://crates.io/crates/resend-rs/0.30.1
[0.30.0]: https://crates.io/crates/resend-rs/0.30.0
[0.29.0]: https://crates.io/crates/resend-rs/0.29.0
[0.28.0]: https://crates.io/crates/resend-rs/0.28.0
[0.27.0]: https://crates.io/crates/resend-rs/0.27.0
[0.26.1]: https://crates.io/crates/resend-rs/0.26.1
[0.26.0]: https://crates.io/crates/resend-rs/0.26.0
[0.25.1]: https://crates.io/crates/resend-rs/0.25.1
[0.25.0]: https://crates.io/crates/resend-rs/0.25.0
[0.24.0]: https://crates.io/crates/resend-rs/0.24.0
[0.23.0]: https://crates.io/crates/resend-rs/0.23.0
[0.22.0]: https://crates.io/crates/resend-rs/0.22.0
[0.21.1]: https://crates.io/crates/resend-rs/0.21.1
[0.21.0]: https://crates.io/crates/resend-rs/0.21.0
[0.20.0]: https://crates.io/crates/resend-rs/0.20.0
[0.19.0]: https://crates.io/crates/resend-rs/0.19.0
[0.18.0]: https://crates.io/crates/resend-rs/0.18.0
[0.17.1]: https://crates.io/crates/resend-rs/0.17.1
[0.17.0]: https://crates.io/crates/resend-rs/0.17.0
[0.16.1]: https://crates.io/crates/resend-rs/0.16.1
[0.16.0]: https://crates.io/crates/resend-rs/0.16.0
[0.15.0]: https://crates.io/crates/resend-rs/0.15.0
[0.14.1]: https://crates.io/crates/resend-rs/0.14.1
[0.14.0]: https://crates.io/crates/resend-rs/0.14.0
[0.13.0]: https://crates.io/crates/resend-rs/0.13.0
[0.12.1]: https://crates.io/crates/resend-rs/0.12.1
[0.12.0]: https://crates.io/crates/resend-rs/0.12.0
[0.11.2]: https://crates.io/crates/resend-rs/0.11.2
[0.11.1]: https://crates.io/crates/resend-rs/0.11.1
[0.11.0]: https://crates.io/crates/resend-rs/0.11.0
[0.10.0]: https://crates.io/crates/resend-rs/0.10.0
[0.9.2]: https://crates.io/crates/resend-rs/0.9.2
[0.9.1]: https://crates.io/crates/resend-rs/0.9.1
[0.9.0]: https://crates.io/crates/resend-rs/0.9.0
[0.8.1]: https://crates.io/crates/resend-rs/0.8.1
[0.8.0]: https://crates.io/crates/resend-rs/0.8.0
[0.7.0]: https://crates.io/crates/resend-rs/0.7.0
[0.6.0]: https://crates.io/crates/resend-rs/0.6.0
[0.5.2]: https://crates.io/crates/resend-rs/0.5.2
[0.5.1]: https://crates.io/crates/resend-rs/0.5.1
[0.5.0]: https://crates.io/crates/resend-rs/0.5.0
[0.4.0]: https://crates.io/crates/resend-rs/0.4.0
[0.3.0]: https://crates.io/crates/resend-rs/0.3.0
[0.2.0]: https://crates.io/crates/resend-rs/0.2.0
[0.1.0]: https://crates.io/crates/resend-rs/0.1.0
