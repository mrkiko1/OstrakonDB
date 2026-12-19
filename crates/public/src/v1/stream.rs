//! The push stream for Partner: Server-Sent Events, one event per feed line, resumable from the last
//! number with `Last-Event-ID`.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::Stream;
use ostrakon_web::{ApiError, Problem};
use tokio::sync::broadcast;

use crate::PublicState;
use crate::key::Key;
use crate::v1::feed::After;

/// Streams one account may hold open at once.
const MAX_STREAMS: u32 = 3;
/// How often an open stream checks its key still works and still has the stream.
const RECHECK: Duration = Duration::from_secs(30);

/// Releases the account's stream slot when the stream ends.
struct Slot(Arc<AtomicU32>);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

struct Feed {
    state: PublicState,
    after: i64,
    waiting: VecDeque<(i64, serde_json::Value)>,
    wake: broadcast::Receiver<i64>,
    key: [u8; 32],
    recheck: tokio::time::Interval,
    _slot: Slot,
}

#[utoipa::path(get, path = "/v1/feed/stream", tag = "feed", params(After),
    responses((status = 200, content_type = "text/event-stream"), (status = "4XX", body = Problem)), security(("key" = [])))]
pub async fn stream(
    State(state): State<PublicState>,
    key: Key,
    headers: HeaderMap,
    Query(q): Query<After>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    if !key.0.plan.limits().stream {
        return Err(ApiError::Forbidden("The live stream comes with Partner. Free keys sync with the changes feed."));
    }
    key.charge(&state, 1).await?;
    let open = state.limits.streams.get_with(key.0.account_id, Arc::default);
    if open.fetch_add(1, Ordering::AcqRel) >= MAX_STREAMS {
        open.fetch_sub(1, Ordering::AcqRel);
        return Err(ApiError::Limited {
            retry_after: 30,
            detail: format!("An account can hold {MAX_STREAMS} streams open at once."),
        });
    }
    let resume = headers.get("last-event-id").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
    // subscribe before the first read, so a number published in between still wakes the stream
    let feed = Feed {
        wake: state.feed.subscribe(),
        after: resume.unwrap_or(q.after).max(0),
        waiting: VecDeque::new(),
        key: key.1,
        recheck: tokio::time::interval(RECHECK),
        _slot: Slot(open),
        state,
    };
    let events = futures_util::stream::unfold(feed, |mut feed| async move {
        loop {
            if let Some((seq, line)) = feed.waiting.pop_front() {
                feed.after = seq;
                let event = Event::default().id(seq.to_string()).data(line.to_string());
                return Some((Ok(event), feed));
            }
            match feed.state.store.changes_after(feed.after).await {
                Ok(lines) if !lines.is_empty() => {
                    feed.waiting.extend(lines);
                    continue;
                }
                Ok(_) => {}
                Err(e) => {
                    tracing::warn!(error = %e, "stream read failed");
                    return None;
                }
            }
            tokio::select! {
                () = feed.state.shutdown.cancelled() => return None,
                _ = feed.recheck.tick() => if !still_allowed(&feed).await { return None },
                woke = feed.wake.recv() => if matches!(woke, Err(broadcast::error::RecvError::Closed)) { return None },
            }
        }
    });
    Ok(Sse::new(events).keep_alive(KeepAlive::new().interval(Duration::from_secs(15))))
}

/// False once the key is revoked, its account deleted or Partner ended. A database that cannot be
/// reached ends the stream too: the consumer reconnects and is checked again.
async fn still_allowed(feed: &Feed) -> bool {
    matches!(feed.state.store.authenticate_key(&feed.key).await, Ok(Some(key)) if key.plan.limits().stream)
}
