//! Asks for the pages of an answer, some ahead, until one is not full.

use std::future::Future;
use std::pin::Pin;

use dbdcx::Error;
use dbdcx::functions::HostContext;
use futures::StreamExt;
use futures::stream::FuturesOrdered;

use crate::http::{self, Url};

/// Requests at a time, at most. Their responses are in memory.
const READ_AHEAD: usize = 4;
/// The parameter for the page
const PAGE: &str = "resultOffset";

type Response = Pin<Box<dyn Future<Output = Result<Vec<u8>, Error>>>>;

/// Returns the pages in their order. The first request is sent alone, then 2 and 4 at a time, so a LIMIT that the first
/// page meets costs one request.
pub struct Pages {
    host: HostContext,
    url: Url,
    pending: FuturesOrdered<Response>,
    /// The records of a full page
    size: u64,
    /// The records before the next page to ask for
    next: u64,
    /// The records before the next page to return
    current: u64,
    ended: bool,
    depth: usize,
}

impl Pages {
    pub fn new(host: HostContext, url: Url, size: u64) -> Self {
        Self {
            host,
            url,
            pending: FuturesOrdered::new(),
            size,
            next: 0,
            current: 0,
            ended: false,
            depth: 1,
        }
    }

    /// The next page; None at the end. After it, [`Self::count`] says what was in it.
    pub async fn next(&mut self) -> Result<Option<Vec<u8>>, Error> {
        while !self.ended && self.pending.len() < self.depth {
            let (host, url) = (self.host, self.url.clone().with(PAGE, self.next));
            self.pending
                .push_back(Box::pin(async move { http::get(host, &url.0).await }));
            self.next += self.size;
        }
        self.depth = (self.depth * 2).min(READ_AHEAD);
        self.pending.next().await.transpose()
    }

    /// Says how many records the last page had, and whether the server said that there are more. A page that is not full
    /// is the last one, unless the server says otherwise: some return fewer records than they were asked for.
    pub fn count(&mut self, records: u64, more: bool) {
        self.current += records;
        if records == 0 || (records < self.size && !more) {
            self.ended = true;
            // The pages that were read ahead are behind the end, also if they are errors
            self.pending = FuturesOrdered::new();
        } else if records != self.size {
            self.pending = FuturesOrdered::new();
            self.next = self.current;
        }
    }
}
