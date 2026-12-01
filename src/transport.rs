//! Transport abstraction used by [`Config`](crate::Config) to execute requests.

#[cfg(not(feature = "blocking"))]
use std::{future::Future, pin::Pin};

/// Executes a fully built HTTP request.
///
/// The client uses this instead of [`reqwest::Client::execute`] whenever an executor is configured
/// with [`ConfigBuilder::request_executor`](crate::ConfigBuilder::request_executor). Implement it
/// to route the SDK's requests through middleware, for example `reqwest-middleware`'s
/// `ClientWithMiddleware` (enabled by the `reqwest-middleware` feature), or a fake transport in
/// tests.
///
/// The client keeps one executor in an [`Arc`](std::sync::Arc) and shares it between all cloned
/// [`Config`](crate::Config) instances. Calls to `execute` may overlap, and the `Send + Sync`
/// bounds make that memory-safe; implementations with mutable state must synchronize it
/// internally (a `Mutex`, atomics, and so on).
///
/// This hook is independent of the `reqwest-middleware` feature. When using `reqwest-middleware`,
/// prefer enabling that feature and using `ConfigBuilder::middleware_client`; this trait is for
/// custom transports, test doubles, or other middleware stacks.
pub trait RequestExecutor: Send + Sync {
    /// Executes `request` and returns its response.
    #[cfg(not(feature = "blocking"))]
    fn execute(
        &self,
        request: reqwest::Request,
    ) -> Pin<Box<dyn Future<Output = crate::Result<reqwest::Response>> + Send + '_>>;

    /// Executes `request` and returns its response.
    #[cfg(feature = "blocking")]
    fn execute(
        &self,
        request: reqwest::blocking::Request,
    ) -> crate::Result<reqwest::blocking::Response>;
}

#[cfg(not(feature = "blocking"))]
impl<F, Fut> RequestExecutor for F
where
    F: Fn(reqwest::Request) -> Fut + Send + Sync,
    Fut: Future<Output = crate::Result<reqwest::Response>> + Send + 'static,
{
    fn execute(
        &self,
        request: reqwest::Request,
    ) -> Pin<Box<dyn Future<Output = crate::Result<reqwest::Response>> + Send + '_>> {
        Box::pin(self(request))
    }
}

#[cfg(feature = "blocking")]
impl<F> RequestExecutor for F
where
    F: Fn(reqwest::blocking::Request) -> crate::Result<reqwest::blocking::Response> + Send + Sync,
{
    fn execute(
        &self,
        request: reqwest::blocking::Request,
    ) -> crate::Result<reqwest::blocking::Response> {
        self(request)
    }
}

#[cfg(all(feature = "reqwest-middleware", not(feature = "blocking")))]
impl RequestExecutor for reqwest_middleware::ClientWithMiddleware {
    fn execute(
        &self,
        request: reqwest::Request,
    ) -> Pin<Box<dyn Future<Output = crate::Result<reqwest::Response>> + Send + '_>> {
        Box::pin(async move {
            Self::execute(self, request)
                .await
                .map_err(crate::Error::from)
        })
    }
}
