//! Helper methods for retrying requests in case of a rate limit error.
//!
//! The [`retry!`](crate::retry!) and [`retry_opts!`](crate::retry_opts) macros are also implemented
//! as slightly-less-verbose alternatives.

use crate::{Error, Result};
use rand::RngExt;
use std::{future::Future, ops::Range, time::Duration};

/// Configuration options for retrying requests.
#[derive(Debug, Clone)]
pub struct RetryOptions {
    /// The amount of milliseconds to wait between requests.
    pub duration_ms: u64,
    /// The range of random jitter to be added on top of `duration_ms`.
    pub jitter_range_ms: Range<u64>,
    /// Maximum amount of retries before returning an error.
    pub max_retries: u32,
}

impl Default for RetryOptions {
    fn default() -> Self {
        Self {
            duration_ms: 1000,
            jitter_range_ms: 0..30,
            max_retries: 3,
        }
    }
}

#[allow(clippy::too_long_first_doc_paragraph)] // It really is not that long though
/// Helper method that executes the passed function. If the function returns [`Ok`],
/// or a non-rate limit related [`Err`] the result is returned immediately. If the function
/// errors due to rate limits, the function will be retried with the specified [`RetryOptions`].
///
/// ## Example
///
/// Listing your API keys:
///
/// ```rust
/// use resend_rs::{
///  rate_limit::{send_with_retry_opts, RetryOptions},
///  Resend, Result, list_opts::ListOptions
///};
///
///#[tokio::main]
///async fn main() -> Result<(), Box<dyn std::error::Error>> {
///  let api_key = std::env::var("RESEND_API_KEY")
///    .ok()
///    .filter(|key| !key.trim().is_empty())
///    .ok_or("Set RESEND_API_KEY")?;
///  let resend = Resend::new(&api_key);
///
///  let retry_opts = RetryOptions::default();
///  let response = send_with_retry_opts(|| resend.api_keys.list(ListOptions::default()), &retry_opts).await;
///  assert!(response.is_ok());
///
///  Ok(())
///}
/// ```
///
/// Sending an email:
///
/// ```rust
/// use resend_rs::{
///  rate_limit::{send_with_retry_opts, RetryOptions},
///  types::CreateEmailBaseOptions,
///};
///use resend_rs::{Resend, Result};
///
///#[tokio::main]
///async fn main() -> Result<(), Box<dyn std::error::Error>> {
///  let api_key = std::env::var("RESEND_API_KEY")
///    .ok()
///    .filter(|key| !key.trim().is_empty())
///    .ok_or("Set RESEND_API_KEY")?;
///  let resend = Resend::new(&api_key);
///
///  // Create email
///  let from = "Acme <onboarding@resend.dev>";
///  let to = ["delivered@resend.dev"];
///  let subject = "Hello World";
///
///  let email =
///    CreateEmailBaseOptions::new(from, to, subject).with_html("<strong>It works!</strong>");
///
///  // Try to send it using default options
///  let retry_opts = RetryOptions::default();
///  let response = send_with_retry_opts(|| resend.emails.send(email.clone()), &retry_opts).await;
///  assert!(response.is_ok());
///
///  Ok(())
///}
/// ```
pub async fn send_with_retry_opts<A: Future<Output = Result<B>> + Send, B: Send>(
    f: impl Fn() -> A + Send,
    opts: &RetryOptions,
    // This is used to test the recursion depth
    #[cfg(test)] retry_count: &mut u32,
) -> Result<B> {
    let res = f().await;

    if let Err(Error::RateLimit {
        ratelimit_reset, ..
    }) = res
    {
        // Base case
        if opts.max_retries == 0 {
            return res;
        }

        #[cfg(test)]
        eprint!("Failed send, trying again...");

        // Decrement retries and try again
        let opts = RetryOptions {
            duration_ms: opts.duration_ms,
            jitter_range_ms: opts.jitter_range_ms.clone(),
            max_retries: opts.max_retries.saturating_sub(1),
        };

        let sleep_millis = ratelimit_reset.map_or(opts.duration_ms, |r| r.saturating_mul(1000));
        // `random_range` panics on an empty range, so treat one (e.g. `0..0`) as "no jitter".
        let jitter = if opts.jitter_range_ms.is_empty() {
            0
        } else {
            rand::rng().random_range(opts.jitter_range_ms.clone())
        };
        futures_timer::Delay::new(Duration::from_millis(sleep_millis + jitter)).await;

        #[cfg(test)]
        {
            *retry_count += 1;
        }

        Box::pin(send_with_retry_opts(
            f,
            &opts,
            #[cfg(test)]
            retry_count,
        ))
        .await
    } else {
        res
    }
}

/// Same as [`send_with_retry_opts`] but uses [`RetryOptions::default`].
#[allow(dead_code)]
pub async fn send_with_retry<A: Future<Output = Result<B>> + Send, B: Send>(
    f: impl Fn() -> A + Send,
) -> Result<B> {
    send_with_retry_opts(
        f,
        &RetryOptions::default(),
        #[cfg(test)]
        &mut 0,
    )
    .await
}

/// Equivalent to [`send_with_retry`].
///
/// ## Example
///
/// ```rust
/// use resend_rs::{
///   retry,
///   Resend, Result, list_opts::ListOptions
/// };
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///   let api_key = std::env::var("RESEND_API_KEY")
///       .ok()
///       .filter(|key| !key.trim().is_empty())
///       .ok_or("Set RESEND_API_KEY")?;
///   let resend = Resend::new(&api_key);
///
///   let response = retry!(resend.api_keys.list(ListOptions::default()));
///   assert!(response.is_ok());
///
///   Ok(())
/// }
/// ```
#[macro_export]
macro_rules! retry {
    ( $f:expr ) => {{
        let retry_opts = $crate::rate_limit::RetryOptions::default();
        $crate::rate_limit::send_with_retry_opts(|| $f, &retry_opts).await
    }};
}

/// Equivalent to [`send_with_retry_opts`].
///
/// ## Example
///
/// ```rust
/// use resend_rs::{
///   rate_limit::{RetryOptions},
///   retry_opts,
///   Resend, Result, list_opts::ListOptions
/// };
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///   let api_key = std::env::var("RESEND_API_KEY")
///       .ok()
///       .filter(|key| !key.trim().is_empty())
///       .ok_or("Set RESEND_API_KEY")?;
///   let resend = Resend::new(&api_key);
///
///   let retry_opts = RetryOptions::default();
///   let response = retry_opts!(resend.api_keys.list(ListOptions::default()), retry_opts);
///   assert!(response.is_ok());
///
///   Ok(())
/// }
/// ```
#[macro_export]
macro_rules! retry_opts {
    ( $f:expr, $opts:expr ) => {{ $crate::rate_limit::send_with_retry_opts(|| $f, &$opts).await }};
}

#[cfg(test)]
#[allow(clippy::needless_return)]
mod test {
    #[cfg(not(feature = "blocking"))]
    use super::{RetryOptions, send_with_retry_opts};
    #[cfg(not(feature = "blocking"))]
    use crate::Error;

    #[tokio_shared_rt::test(shared = true)]
    #[serial_test::serial]
    #[cfg(not(feature = "blocking"))]
    async fn test_retry_count_err() {
        let mut run_count = 0u32;

        let f = || async {
            let err = Error::RateLimit {
                body: String::new(),
                ratelimit_limit: Some(10),
                ratelimit_remaining: Some(10),
                ratelimit_reset: Some(1),
            };
            Result::<(), Error>::Err(err)
        };
        let mut opts = RetryOptions::default();

        let res = send_with_retry_opts(f, &opts, &mut run_count).await;

        assert!(res.is_err());
        assert_eq!(run_count, 3);

        run_count = 0;
        opts.max_retries = 2;
        let res = send_with_retry_opts(f, &opts, &mut run_count).await;
        assert!(res.is_err());
        assert_eq!(run_count, 2);

        run_count = 0;
        opts.max_retries = 0;
        let res = send_with_retry_opts(f, &opts, &mut run_count).await;
        assert!(res.is_err());
        assert_eq!(run_count, 0);
    }

    /// The wait between retries must not block the executor thread: another task running on
    /// the same single-threaded runtime has to make progress while a retry is pending.
    #[tokio::test(flavor = "current_thread")]
    #[cfg(not(feature = "blocking"))]
    async fn test_retry_does_not_block_executor() {
        use std::sync::atomic::{AtomicU32, Ordering};

        let ticks = AtomicU32::new(0);
        let ticks_seen_on_retry = AtomicU32::new(0);
        let calls = AtomicU32::new(0);

        let f = || async {
            if calls.fetch_add(1, Ordering::SeqCst) == 1 {
                ticks_seen_on_retry.store(ticks.load(Ordering::SeqCst), Ordering::SeqCst);
                return Result::<(), Error>::Ok(());
            }
            Err(Error::RateLimit {
                body: String::new(),
                ratelimit_limit: None,
                ratelimit_remaining: None,
                ratelimit_reset: None,
            })
        };
        let opts = RetryOptions {
            duration_ms: 200,
            jitter_range_ms: 0..1,
            max_retries: 1,
        };

        let ticker = async {
            for _ in 0..5 {
                let _ = ticks.fetch_add(1, Ordering::SeqCst);
                tokio::task::yield_now().await;
            }
        };

        let mut retry_count = 0u32;
        let (res, ()) = tokio::join!(send_with_retry_opts(f, &opts, &mut retry_count), ticker);

        assert!(res.is_ok());
        assert_eq!(retry_count, 1);
        assert!(
            ticks_seen_on_retry.load(Ordering::SeqCst) > 0,
            "other tasks were starved while waiting to retry"
        );
    }

    /// An empty jitter range (e.g. `0..0`, meaning "no jitter") must not panic.
    #[tokio::test]
    #[cfg(not(feature = "blocking"))]
    async fn test_retry_empty_jitter_range() {
        let mut retry_count = 0u32;

        let f = || async {
            Result::<(), Error>::Err(Error::RateLimit {
                body: String::new(),
                ratelimit_limit: None,
                ratelimit_remaining: None,
                ratelimit_reset: Some(0),
            })
        };
        let opts = RetryOptions {
            duration_ms: 0,
            jitter_range_ms: 0..0,
            max_retries: 1,
        };

        let res = send_with_retry_opts(f, &opts, &mut retry_count).await;

        assert!(res.is_err());
        assert_eq!(retry_count, 1);
    }

    #[tokio_shared_rt::test(shared = true)]
    #[serial_test::serial]
    #[cfg(not(feature = "blocking"))]
    async fn test_retry_count_ok() {
        let mut retry_count = 0u32;

        let f = || async { Result::<(), Error>::Ok(()) };
        let opts = RetryOptions::default();

        let res = send_with_retry_opts(f, &opts, &mut retry_count).await;

        assert!(res.is_ok());
        assert_eq!(retry_count, 0);
    }
}
