//! Complaints, requests for legal advice, prosecutions, the office's supervision
//! view and what a paper is linked to. Handlers translate; the rules are in
//! `domain/matters.rs`, `domain/prosecutions.rs` and `domain/supervision.rs`.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use super::{acting, ApiError, AppState};
use crate::domain::documents::{self, Document};
use crate::domain::matters::{self, Viewer};
use crate::domain::{prosecutions, supervision};

type ApiResult<T> = Result<Json<T>, ApiError>;

#[derive(Deserialize)]
pub struct KindQuery {
    kind: String,
}

pub async fn list_matters(
    State(s): State<AppState>,
    Query(q): Query<KindQuery>,
) -> ApiResult<Vec<matters::Matter>> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::list(
            &s.pool,
            &q.kind,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn matters_summary(State(s): State<AppState>) -> ApiResult<matters::Summary> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::summary(
            &s.pool,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn create_matter(
    State(s): State<AppState>,
    Json(input): Json<matters::NewMatter>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::create(
            &s.pool,
            input,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn get_matter(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::detail(
            &s.pool,
            &id,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn update_matter(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<matters::Particulars>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::update(
            &s.pool,
            &id,
            input,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn assign_matter(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<matters::AssignInput>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::assign(
            &s.pool,
            &id,
            input,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn matter_action(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<matters::ActionInput>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::add_action(
            &s.pool,
            &id,
            input,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn close_matter(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<matters::CloseInput>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::close(
            &s.pool,
            &id,
            input,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

#[derive(Deserialize, Default)]
pub struct ReopenBody {
    note: Option<String>,
}

pub async fn reopen_matter(
    State(s): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<ReopenBody>>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    let note = body.and_then(|Json(b)| b.note);
    Ok(Json(
        matters::reopen(
            &s.pool,
            &id,
            note,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileBody {
    file_id: Option<String>,
}

pub async fn link_matter_file(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(b): Json<FileBody>,
) -> ApiResult<matters::Detail> {
    let (actor, set) = acting(&s).await?;
    Ok(Json(
        matters::link_file(
            &s.pool,
            &id,
            b.file_id,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?,
    ))
}

pub async fn list_prosecutions(
    State(s): State<AppState>,
) -> ApiResult<Vec<prosecutions::Proceeding>> {
    acting(&s).await?;
    Ok(Json(
        prosecutions::list(&s.pool, chrono::Utc::now().timestamp_millis())
            .await
            .map_err(crate::domain::error::DomainError::from)?,
    ))
}

pub async fn supervision_overview(State(s): State<AppState>) -> ApiResult<supervision::Overview> {
    let (actor, set) = acting(&s).await?;
    supervision::require(&actor, &set)?;
    Ok(Json(supervision::overview(&s.pool).await?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkBody {
    file_id: Option<String>,
    matter_id: Option<String>,
}

/// Relates a paper to one more file or matter. The person must be able to open the paper and
/// to deal with what they link it to: linking is never a way round a restriction, because a
/// paper is as restricted as the most restricted record it is about.
pub async fn link_document(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(b): Json<LinkBody>,
) -> ApiResult<Document> {
    let doc = super::open_document(&s, &id).await?;
    if let Some(matter_id) = b.matter_id.as_deref() {
        let (actor, set) = acting(&s).await?;
        let detail = matters::detail(
            &s.pool,
            matter_id,
            &Viewer {
                actor: &actor,
                set: &set,
            },
        )
        .await?;
        if !detail.matter.may_handle {
            return Err(ApiError(
                StatusCode::FORBIDDEN,
                "FORBIDDEN",
                "That one is with a colleague.".to_string(),
            ));
        }
    }
    let by = s.security.actor().map(|a| a.name);
    let _ = doc;
    Ok(Json(
        documents::link(
            &s.pool,
            &id,
            b.file_id.as_deref(),
            b.matter_id.as_deref(),
            by.as_deref(),
        )
        .await?,
    ))
}

pub async fn unlink_document(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(b): Query<LinkBody>,
) -> ApiResult<Document> {
    super::open_document(&s, &id).await?;
    Ok(Json(
        documents::unlink(&s.pool, &id, b.file_id.as_deref(), b.matter_id.as_deref()).await?,
    ))
}
