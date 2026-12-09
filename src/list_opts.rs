use std::{collections::HashMap, ops::Index};

use reqwest::Method;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{Config, Result};

#[derive(Debug, Clone, Copy)]
pub struct ListBefore {}

#[derive(Debug, Clone, Copy)]
pub struct ListAfter {}

#[derive(Debug, Clone, Copy)]
pub struct TimeNotSpecified {}

pub trait AfterPagination {}

impl AfterPagination for TimeNotSpecified {}

impl AfterPagination for ListAfter {}

/// Query parameters for retrieving a list of things.
///
/// Note that [`ListOptions::default()`] applies no filters.
///
/// See <https://resend.com/docs/pagination> for more information.
///
/// ## Example
///
/// ```
/// # use resend_rs::list_opts::ListOptions;
/// let list_opts = ListOptions::default()
///   .with_limit(3)
///   .list_before("71f170f3-826e-47e3-9128-a5958e3b375e");
/// ```
///
/// ## Fetching every item
///
/// From March 9, 2027, the API keys, broadcasts, domains, segments and segment contacts list
/// endpoints return only the first 100 items when no `limit` is set (check `has_more`). To fetch
/// every item, use their `list_all` methods, which follow the pagination cursors for you:
///
/// ```rust,no_run
/// # use resend_rs::{Resend, Result, list_opts::ListOptions};
/// # async fn run(resend: Resend) -> Result<()> {
/// let domains = resend.domains.list_all(ListOptions::default()).await?;
/// let segment_id = "78261eea-8f8b-4381-83c6-79fa7120f1cf";
/// let list_opts = ListOptions::default().with_limit(50);
/// let contacts = resend.segments.list_all_contacts(segment_id, list_opts).await?;
/// # Ok(())
/// # }
/// ```
#[must_use]
#[derive(Debug, Clone, Serialize)]
pub struct ListOptions<List = TimeNotSpecified> {
    #[serde(skip)]
    list: std::marker::PhantomData<List>,

    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u8>,

    #[serde(rename = "before")]
    before_id: Option<String>,

    #[serde(rename = "after")]
    after_id: Option<String>,

    #[serde(flatten)]
    other: Option<HashMap<String, Value>>,
}

impl Default for ListOptions {
    /// Applies no filters (old default behavior).
    fn default() -> Self {
        Self {
            list: std::marker::PhantomData::<TimeNotSpecified>,
            limit: None,
            before_id: None,
            after_id: None,
            other: None,
        }
    }
}

impl<T> ListOptions<T> {
    /// Number of things to retrieve. If no limit is provided then the default limit will be used
    /// which varies from endpoint to endpoint, consult the specific method's documentation.
    ///
    /// - min: 1
    /// - max: 100
    #[inline]
    pub const fn with_limit(mut self, limit: u8) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Use this to add any arbitrary key value pairs.
    pub fn with_other(mut self, key: &str, value: Value) -> Self {
        let other = self.other.get_or_insert_with(HashMap::new);
        let _old = other.insert(key.to_owned(), value);

        self
    }
}

impl ListOptions<TimeNotSpecified> {
    /// The id before which we'll retrieve the items. This id will *not* be included in the list.
    #[inline]
    pub fn list_before(self, id: &str) -> ListOptions<ListBefore> {
        ListOptions::<ListBefore> {
            list: std::marker::PhantomData,
            limit: self.limit,
            before_id: Some(id.to_string()),
            after_id: None,
            other: self.other,
        }
    }

    /// The id after which we'll retrieve the items. This id will *not* be included in the list.
    #[inline]
    pub fn list_after(self, id: &str) -> ListOptions<ListAfter> {
        ListOptions::<ListAfter> {
            list: std::marker::PhantomData,
            limit: self.limit,
            before_id: None,
            after_id: Some(id.to_string()),
            other: self.other,
        }
    }
}

/// Paginated response.
///
/// See <https://resend.com/docs/pagination> for more information.
#[must_use]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResponse<T> {
    pub has_more: bool,
    pub data: Vec<T>,
}

impl<T> Index<usize> for ListResponse<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        #[allow(clippy::indexing_slicing)]
        &self.data[index]
    }
}

impl<T> ListResponse<T> {
    /// Equivalent to `self.data.is_empty()`.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Equivalent to `self.data.len()`.
    #[inline]
    pub fn len(&self) -> usize {
        self.data.len()
    }
}

/// Page size used by the `list_all` methods when the caller sets no limit.
const LIST_ALL_DEFAULT_LIMIT: u8 = 100;

/// An item of a paginated list, identified by the id used as the `after` cursor.
pub(crate) trait ListItem {
    fn cursor_id(&self) -> &str;
}

macro_rules! impl_list_item {
    ($($ty:ty),* $(,)?) => {
        $(impl ListItem for $ty {
            fn cursor_id(&self) -> &str {
                &self.id
            }
        })*
    };
}

impl_list_item!(
    crate::types::ApiKey,
    crate::types::Broadcast,
    crate::types::Contact,
    crate::types::Domain,
    crate::types::Segment,
);

/// Fetches every item of a cursor-paginated `GET` endpoint.
///
/// Requests pages of `limit` items (100 when unset), passing the id of the last item of each page
/// as `after`, until the API reports `has_more = false`.
#[maybe_async::maybe_async]
pub(crate) async fn list_all<T>(
    config: &Config,
    path: &str,
    list_opts: ListOptions,
) -> Result<Vec<T>>
where
    T: DeserializeOwned + ListItem,
{
    let mut list_opts = ListOptions {
        limit: Some(list_opts.limit.unwrap_or(LIST_ALL_DEFAULT_LIMIT)),
        ..list_opts
    };
    let mut items = Vec::new();

    loop {
        let request = config.build(Method::GET, path).query(&list_opts);
        let response = config.send(request).await?;
        let page = response.json::<ListResponse<T>>().await?;

        let last_id = page.data.last().map(|item| item.cursor_id().to_owned());
        items.extend(page.data);

        let Some(last_id) = last_id.filter(|_| page.has_more) else {
            break;
        };
        list_opts.after_id = Some(last_id);
    }

    Ok(items)
}

#[cfg(test)]
#[cfg(not(feature = "blocking"))]
#[allow(clippy::unwrap_used)]
mod test {
    use std::sync::{Arc, Mutex};

    use super::ListOptions;
    use crate::{Config, Resend};

    type Requests = Arc<Mutex<Vec<String>>>;

    const EMPTY_PAGE: &str = r#"{"object":"list","has_more":false,"data":[]}"#;

    /// Builds a client whose requests are answered by `respond_to_query` and returns it together
    /// with the `path?query` of every request it made.
    fn fake_client(respond_to_query: fn(Option<&str>) -> String) -> (Resend, Requests) {
        let requests = Requests::default();
        let recorded = Arc::clone(&requests);

        let executor = move |request: reqwest::Request| {
            let url = request.url();
            let query = url.query().unwrap_or_default();
            let line = format!("{}?{query}", url.path());
            recorded.lock().unwrap().push(line);
            let body = respond_to_query(url.query());

            async move {
                let response = axum::http::Response::builder()
                    .header("content-type", "application/json")
                    .body(body)
                    .unwrap();
                Ok::<_, crate::Error>(reqwest::Response::from(response))
            }
        };

        let config = Config::builder("re_test")
            .rate_limit(None)
            .request_executor(executor)
            .build();

        (Resend::with_config(config), requests)
    }

    fn page(has_more: bool, ids: &[&str]) -> String {
        let data = ids
            .iter()
            .map(|id| format!(r#"{{"id":"{id}","name":"{id}","created_at":"2026-01-01"}}"#))
            .collect::<Vec<_>>()
            .join(",");

        format!(r#"{{"object":"list","has_more":{has_more},"data":[{data}]}}"#)
    }

    fn three_pages(query: Option<&str>) -> String {
        let query = query.unwrap_or_default();
        let after = query.split('&').find_map(|kv| kv.strip_prefix("after="));

        match after {
            None => page(true, &["seg_1", "seg_2"]),
            Some("seg_2") => page(true, &["seg_3"]),
            Some("seg_3") => page(false, &["seg_4"]),
            Some(other) => panic!("unexpected after cursor: {other}"),
        }
    }

    #[tokio::test]
    async fn list_all_walks_pages_with_after_cursor() {
        let (resend, requests) = fake_client(three_pages);

        let opts = ListOptions::default();
        let segments = resend.segments.list_all(opts).await.unwrap();

        let ids = segments.iter().map(|s| s.id.to_string()).collect::<Vec<_>>();
        assert_eq!(ids, ["seg_1", "seg_2", "seg_3", "seg_4"]);
        assert_eq!(
            *requests.lock().unwrap(),
            [
                "/segments?limit=100",
                "/segments?limit=100&after=seg_2",
                "/segments?limit=100&after=seg_3",
            ]
        );
    }

    #[tokio::test]
    async fn list_all_stops_when_has_more_is_false() {
        let (resend, requests) = fake_client(|_| page(false, &["seg_1"]));

        let opts = ListOptions::default();
        let segments = resend.segments.list_all(opts).await.unwrap();

        assert_eq!(segments.len(), 1);
        assert_eq!(*requests.lock().unwrap(), ["/segments?limit=100"]);
    }

    #[tokio::test]
    async fn list_all_uses_caller_limit_and_filters() {
        let (resend, requests) = fake_client(|_| EMPTY_PAGE.to_owned());

        let opts = ListOptions::default()
            .with_limit(2)
            .with_other("status", serde_json::json!("active"));
        let contacts = resend.segments.list_all_contacts("seg_abc", opts);
        assert!(contacts.await.unwrap().is_empty());

        assert_eq!(
            *requests.lock().unwrap(),
            ["/segments/seg_abc/contacts?limit=2&status=active"]
        );
    }

    #[tokio::test]
    async fn list_without_limit_still_sends_no_limit() {
        let (resend, requests) = fake_client(|_| EMPTY_PAGE.to_owned());

        let opts = ListOptions::default();
        let _page = resend.segments.list(opts).await.unwrap();
        let opts = ListOptions::default().with_limit(5);
        let _page = resend.segments.list(opts).await.unwrap();

        assert_eq!(
            *requests.lock().unwrap(),
            ["/segments?", "/segments?limit=5"]
        );
    }
}

