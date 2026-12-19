//! Appeals. No email is collected: whoever files one gets a secret link, and the status is read by
//! sending that secret back. A domain's owner proves control with a DNS TXT record.

use axum::Json;
use axum::extract::{Multipart, State};
use ostrakon_auth::Secret;
use ostrakon_domain::appeal::{ANSWER_DAYS, DNS_LABEL, MAX_REASON};
use ostrakon_domain::intake::Refusal;
use ostrakon_domain::{AppealProof, AppealStatus, Domain, EntryKind, Subject, Url};
use ostrakon_store::{AppealError, AppealView, NewAppeal, NewEvidence};
use ostrakon_web::{ApiError, Body, ClientIp, Problem};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use super::per_ip;
use crate::session::Session;
use crate::{PublicState, review_copy};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DnsProof {
    /// Where the TXT record goes.
    pub name: String,
    /// What it must say.
    pub value: String,
    pub verified: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AppealOut {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: EntryKind,
    /// The domain or link, or for an image its SHA-256.
    pub entry: String,
    pub status: AppealStatus,
    pub reply: Option<String>,
    pub dns: Option<DnsProof>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub decided_at: Option<OffsetDateTime>,
    /// The target answer time, in days.
    pub answer_days: u8,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Filed {
    /// Keep it: it is the only way to read the answer, and is never shown again.
    pub secret: String,
    pub appeal: AppealOut,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct StatusQuery {
    pub secret: String,
}

/// The host whose DNS proves control, for a domain or link entry.
fn proof_host(a: &AppealView) -> Option<String> {
    let value = a.value.as_deref()?;
    match a.kind {
        EntryKind::Domain => Some(value.to_owned()),
        EntryKind::Url => Some(value.split(['/', ':']).next()?.to_owned()),
        EntryKind::Image => None,
    }
}

impl From<AppealView> for AppealOut {
    fn from(a: AppealView) -> Self {
        let dns = a.dns_token.clone().zip(proof_host(&a)).map(|(value, host)| DnsProof {
            name: format!("{DNS_LABEL}.{host}"),
            value,
            verified: a.dns_verified,
        });
        let entry = a
            .value
            .clone()
            .or_else(|| a.sha256.as_deref().map(|s| data_encoding::HEXLOWER.encode(s)))
            .unwrap_or_default();
        Self {
            id: a.id,
            kind: a.kind,
            entry,
            status: a.status,
            reply: a.reply,
            dns,
            created_at: a.created_at,
            decided_at: a.decided_at,
            answer_days: ANSWER_DAYS,
        }
    }
}

/// Multipart: `entry_id`, `reason`, and for an image entry optionally `file`, the image itself,
/// kept at most 72 hours for the reviewer.
#[utoipa::path(post, path = "/site/appeals", tag = "appeals", request_body(content_type = "multipart/form-data"),
    responses((status = 200, body = Filed), (status = "4XX", body = Problem)))]
pub async fn create(
    State(state): State<PublicState>,
    ip: ClientIp,
    session: Option<Session>,
    mut form: Multipart,
) -> Result<Json<Filed>, ApiError> {
    per_ip(&state, ip)?;
    let (mut entry, mut reason, mut file) = (None, None, None);
    while let Some(field) =
        form.next_field().await.map_err(|_| ApiError::BadRequest("The form could not be read.".into()))?
    {
        let name = field.name().unwrap_or_default().to_owned();
        let bytes = field.bytes().await.map_err(|_| ApiError::TooLarge("Images can be up to 10 MB."))?;
        let text = || {
            String::from_utf8(bytes.to_vec())
                .map_err(|_| ApiError::BadRequest("Form fields must be UTF-8 text.".into()))
        };
        match name.as_str() {
            "entry_id" => {
                entry = Some(
                    text()?
                        .trim()
                        .parse::<Uuid>()
                        .map_err(|_| ApiError::BadRequest("That entry id is not valid.".into()))?,
                );
            }
            "reason" => reason = Some(text()?.trim().to_owned()),
            "file" if !bytes.is_empty() => file = Some(bytes),
            _ => {}
        }
    }
    let entry = entry.ok_or_else(|| ApiError::BadRequest("Say which entry you appeal.".into()))?;
    let reason = reason.unwrap_or_default();
    if reason.is_empty() || reason.chars().count() > MAX_REASON || reason.chars().any(|c| c.is_control() && c != '\n') {
        return Err(ApiError::BadRequest(format!("Explain why the entry is wrong, in up to {MAX_REASON} characters.")));
    }
    let listed = state.store.entry(entry).await?.filter(|e| e.status.is_published());
    let listed = listed.ok_or(ApiError::NotFound("That entry is not listed, so there is nothing to appeal."))?;
    let proof = match (listed.kind, listed.value.as_deref()) {
        (EntryKind::Domain, _) => AppealProof::Dns,
        (EntryKind::Url, Some(v)) => {
            let host = Url::parse(&format!("https://{v}")).map(|u| u.host().clone()).or_else(|_| Domain::parse(v));
            match host {
                Ok(h) if state.store.refusal_for(&Subject::Domain(h.clone())).await? == Some(Refusal::SharedHost) => {
                    AppealProof::None
                }
                _ => AppealProof::Dns,
            }
        }
        _ => AppealProof::None,
    };
    // the image is read before anything is filed, so a bad one leaves no appeal behind
    let copy = match (file, listed.kind) {
        (Some(file), EntryKind::Image) => Some(review_copy::prepare_bounded(&state.limits.images, file).await?.1),
        _ => None,
    };
    let secret = Secret::new().map_err(ApiError::internal)?;
    let token = match proof {
        AppealProof::Dns => {
            Some(format!("ostrakon-verify={}", &Secret::new().map_err(ApiError::internal)?.expose()[..22]))
        }
        AppealProof::None => None,
    };
    let appeal = NewAppeal {
        entry,
        account: session.map(|Session(s)| s.account_id),
        secret_hash: &secret.hash(),
        proof,
        dns_token: token.as_deref(),
        reason: &reason,
    };
    let id = state.store.create_appeal(appeal).await.map_err(|e| match e {
        AppealError::NotListed | AppealError::AlreadyDecided => {
            ApiError::NotFound("That entry is not listed, so there is nothing to appeal.")
        }
        AppealError::TooMany => ApiError::Conflict(e.to_string()),
        AppealError::Database(e) => e.into(),
    })?;
    if let Some(copy) = copy {
        let stored = state.evidence.write(&copy).await.map_err(ApiError::internal)?;
        let evidence = NewEvidence {
            file_name: stored.file_name,
            sealed_key: stored.sealed_key,
            media_type: review_copy::MEDIA_TYPE,
            text_read: None,
            qr_target: None,
        };
        state.store.attach_appeal_image(id, &evidence).await?;
    }
    let view = state
        .store
        .appeal_by_secret(&secret.hash())
        .await?
        .ok_or_else(|| ApiError::internal("the new appeal vanished"))?;
    Ok(Json(Filed { secret: secret.expose().to_owned(), appeal: view.into() }))
}

#[utoipa::path(post, path = "/site/appeals/status", tag = "appeals", request_body = StatusQuery, responses((status = 200, body = AppealOut), (status = "4XX", body = Problem)))]
pub async fn status(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(q): Body<StatusQuery>,
) -> Result<Json<AppealOut>, ApiError> {
    per_ip(&state, ip)?;
    let view = state.store.appeal_by_secret(&Secret::hash_of(&q.secret)).await?;
    Ok(Json(view.ok_or(ApiError::NotFound("No appeal has that link. Check you copied all of it."))?.into()))
}

/// Looks for the TXT record now. DNS changes can take a while to show; try again later if not.
#[utoipa::path(post, path = "/site/appeals/dns", tag = "appeals", request_body = StatusQuery, responses((status = 200, body = AppealOut), (status = "4XX", body = Problem)))]
pub async fn check_dns(
    State(state): State<PublicState>,
    ip: ClientIp,
    Body(q): Body<StatusQuery>,
) -> Result<Json<AppealOut>, ApiError> {
    per_ip(&state, ip)?;
    let hash = Secret::hash_of(&q.secret);
    let view = state.store.appeal_by_secret(&hash).await?.ok_or(ApiError::NotFound("No appeal has that link."))?;
    let (Some(token), Some(host)) = (view.dns_token.clone(), proof_host(&view)) else {
        return Err(ApiError::BadRequest("This appeal needs no DNS record.".into()));
    };
    if !view.dns_verified && crate::dns::txt_contains(&format!("{DNS_LABEL}.{host}"), &token).await {
        state.store.mark_dns_verified(view.id).await?;
    }
    let view = state.store.appeal_by_secret(&hash).await?.ok_or(ApiError::NotFound("No appeal has that link."))?;
    Ok(Json(view.into()))
}

/// The appeals this account filed while signed in.
#[utoipa::path(get, path = "/site/appeals", tag = "appeals", responses((status = 200, body = Vec<AppealOut>), (status = "4XX", body = Problem)))]
pub async fn mine(State(state): State<PublicState>, Session(s): Session) -> Result<Json<Vec<AppealOut>>, ApiError> {
    Ok(Json(state.store.appeals_of(s.account_id).await?.into_iter().map(AppealOut::from).collect()))
}
