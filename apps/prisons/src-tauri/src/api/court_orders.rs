//! `/api/prisons/court/**`: court orders arriving as files (docs/interchange/
//! court-prison.md). Files travel as base64; the window's own dialogs choose
//! where they come from and go to. Every route names its permission.

use axum::extract::{Path, State};
use axum::{Extension, Json};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};

use super::error::ApiError;
use super::guard::{Need, RouteTable};
use super::write;
use crate::domain::authz::{perm, Actor};
use crate::domain::court_orders::{self, CourtLink, FacilityIdentity, Imported, IncomingOrder};
use crate::domain::error::DomainError;
use crate::node::NodeRef;

type Api<T> = Result<Json<T>, ApiError>;

pub fn routes(node: NodeRef) -> RouteTable {
    use perm::*;
    RouteTable::new(node)
        .get(
            "/api/prisons/court/identity",
            Need::Perm(COURT_MANAGE),
            get_identity,
        )
        .post(
            "/api/prisons/court/identity",
            Need::Perm(NODE_MANAGE),
            create_identity,
        )
        .get(
            "/api/prisons/court/links",
            Need::Perm(COURT_MANAGE),
            list_links,
        )
        .post(
            "/api/prisons/court/links",
            Need::Perm(NODE_MANAGE),
            create_invite,
        )
        .post(
            "/api/prisons/court/links/{id}/trust",
            Need::Perm(NODE_MANAGE),
            trust_link,
        )
        .post(
            "/api/prisons/court/links/{id}/revoke",
            Need::Perm(NODE_MANAGE),
            revoke_link,
        )
        .post(
            "/api/prisons/court/import",
            Need::Perm(COURT_MANAGE),
            import_package,
        )
        .get(
            "/api/prisons/court/orders",
            Need::Perm(COURT_MANAGE),
            list_orders,
        )
        .post(
            "/api/prisons/court/orders/{id}/record",
            Need::Perm(CUSTODY_EDIT),
            record_order,
        )
        .post(
            "/api/prisons/court/orders/{id}/return",
            Need::Perm(COURT_MANAGE),
            return_order,
        )
        .post(
            "/api/prisons/court/orders/{id}/report",
            Need::Perm(CUSTODY_EDIT),
            report_order,
        )
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WithFile<T: Serialize> {
    #[serde(flatten)]
    value: T,
    file: String,
    name: String,
    /// How the sealed package was sent on: queued for the postbox, or left for the file.
    #[serde(skip_serializing_if = "Option::is_none")]
    delivery: Option<serde_json::Value>,
}

fn decode(file: &str) -> Result<Vec<u8>, ApiError> {
    B64.decode(file)
        .map_err(|_| DomainError::rejected("That is not a package file.").into())
}

async fn get_identity(State(node): State<NodeRef>) -> Api<Option<FacilityIdentity>> {
    let mut c = node.pool.acquire().await?;
    Ok(Json(court_orders::get_identity(&mut c).await?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IdentityBody {
    name: String,
    jurisdiction: Option<String>,
}

async fn create_identity(
    State(node): State<NodeRef>,
    Extension(actor): Extension<Actor>,
    Json(b): Json<IdentityBody>,
) -> Api<FacilityIdentity> {
    Ok(Json(
        write(&node, |c| {
            Box::pin(async move {
                Ok(
                    court_orders::create_identity(c, &actor, &b.name, b.jurisdiction.as_deref())
                        .await?,
                )
            })
        })
        .await?,
    ))
}

async fn list_links(State(node): State<NodeRef>) -> Api<Vec<CourtLink>> {
    let mut c = node.pool.acquire().await?;
    Ok(Json(court_orders::list_links(&mut c).await?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InviteBody {
    intended_court: String,
    valid_days: i64,
    /// The registry's postbox address, to send the invitation through the postbox as well as giving the file.
    address: Option<String>,
}

async fn create_invite(
    State(node): State<NodeRef>,
    Extension(actor): Extension<Actor>,
    Json(b): Json<InviteBody>,
) -> Api<WithFile<CourtLink>> {
    let (intended, days, address) = (b.intended_court.clone(), b.valid_days, b.address.clone());
    let (link, bytes) = write(&node, |c| {
        Box::pin(async move { Ok(court_orders::create_invite(c, &actor, &intended, days).await?) })
    })
    .await?;
    if let Some(address) = address.as_deref().filter(|a| !a.trim().is_empty()) {
        super::relay::send_invite(&node, &link.id, address, &bytes).await?;
    }
    Ok(Json(WithFile {
        value: link,
        file: B64.encode(bytes),
        name: "prison-invitation.pxpkg".into(),
        delivery: None,
    }))
}

#[derive(Deserialize)]
struct TrustBody {
    fingerprint: String,
}

async fn trust_link(
    State(node): State<NodeRef>,
    Extension(actor): Extension<Actor>,
    Path(id): Path<String>,
    Json(b): Json<TrustBody>,
) -> Api<WithFile<CourtLink>> {
    let (link, bytes) = write(&node, |c| {
        Box::pin(async move { Ok(court_orders::trust_link(c, &actor, &id, &b.fingerprint).await?) })
    })
    .await?;
    let delivery = super::relay::deliver(&node, &bytes).await;
    Ok(Json(WithFile {
        value: link,
        file: B64.encode(bytes),
        name: "prison-confirmation.pxpkg".into(),
        delivery: Some(delivery),
    }))
}

#[derive(Deserialize)]
struct ReasonBody {
    reason: String,
}

async fn revoke_link(
    State(node): State<NodeRef>,
    Extension(actor): Extension<Actor>,
    Path(id): Path<String>,
    Json(b): Json<ReasonBody>,
) -> Api<WithFile<CourtLink>> {
    let (link, bytes) = write(&node, |c| {
        Box::pin(async move { Ok(court_orders::revoke_link(c, &actor, &id, &b.reason).await?) })
    })
    .await?;
    let delivery = super::relay::deliver(&node, &bytes).await;
    Ok(Json(WithFile {
        value: link,
        file: B64.encode(bytes),
        name: "prison-revocation.pxpkg".into(),
        delivery: Some(delivery),
    }))
}

#[derive(Deserialize)]
struct FileBody {
    file: String,
}

async fn import_package(State(node): State<NodeRef>, Json(b): Json<FileBody>) -> Api<Imported> {
    let bytes = decode(&b.file)?;
    Ok(Json(
        write(&node, |c| {
            Box::pin(async move { Ok(court_orders::import_package(c, &bytes).await?) })
        })
        .await?,
    ))
}

async fn list_orders(State(node): State<NodeRef>) -> Api<Vec<IncomingOrder>> {
    let mut c = node.pool.acquire().await?;
    Ok(Json(court_orders::list_incoming(&mut c).await?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecordBody {
    prisoner_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Recorded {
    instrument_id: String,
}

async fn record_order(
    State(node): State<NodeRef>,
    Extension(actor): Extension<Actor>,
    Path(id): Path<String>,
    Json(b): Json<RecordBody>,
) -> Api<WithFile<Recorded>> {
    let (instrument_id, bytes) = write(&node, |c| {
        Box::pin(
            async move { Ok(court_orders::record_order(c, &actor, &id, &b.prisoner_id).await?) },
        )
    })
    .await?;
    let delivery = super::relay::deliver(&node, &bytes).await;
    Ok(Json(WithFile {
        value: Recorded { instrument_id },
        file: B64.encode(bytes),
        name: "custody-receipt.pxpkg".into(),
        delivery: Some(delivery),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportBody {
    event: String,
    occurred_at: i64,
    note: Option<String>,
}

async fn report_order(
    State(node): State<NodeRef>,
    Extension(actor): Extension<Actor>,
    Path(id): Path<String>,
    Json(b): Json<ReportBody>,
) -> Api<WithFile<Returned>> {
    let bytes = write(&node, |c| {
        Box::pin(async move {
            Ok(court_orders::report_to_court(
                c,
                &actor,
                &id,
                &b.event,
                b.occurred_at,
                b.note.as_deref(),
            )
            .await?)
        })
    })
    .await?;
    let delivery = super::relay::deliver(&node, &bytes).await;
    Ok(Json(WithFile {
        value: Returned {},
        file: B64.encode(bytes),
        name: "custody-report.pxpkg".into(),
        delivery: Some(delivery),
    }))
}

#[derive(Deserialize)]
struct ReturnBody {
    reason: String,
}

#[derive(Serialize)]
struct Returned {}

async fn return_order(
    State(node): State<NodeRef>,
    Extension(actor): Extension<Actor>,
    Path(id): Path<String>,
    Json(b): Json<ReturnBody>,
) -> Api<WithFile<Returned>> {
    let bytes = write(&node, |c| {
        Box::pin(async move { Ok(court_orders::return_order(c, &actor, &id, &b.reason).await?) })
    })
    .await?;
    let delivery = super::relay::deliver(&node, &bytes).await;
    Ok(Json(WithFile {
        value: Returned {},
        file: B64.encode(bytes),
        name: "custody-receipt.pxpkg".into(),
        delivery: Some(delivery),
    }))
}
