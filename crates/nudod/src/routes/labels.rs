//! Label routes: list a project's labels, rename and recolour one, delete one. Labels are
//! created and given to tasks through the task routes (ADR 0029, ADR 0144).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use nudo_core::api::{LabelsQuery, UpdateLabel};
use nudo_core::model::{Label, LabelId, LabelSummary};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::extract::{Actor, ApiJson, ApiPath, ApiQuery};
use crate::writes::Writer;

/// The labels of a project, by name, with their open tasks (404 if there is no such
/// project).
pub(crate) async fn list_labels(
    State(state): State<AppState>,
    Actor(actor): Actor,
    ApiQuery(query): ApiQuery<LabelsQuery>,
) -> ApiResult<Json<Vec<LabelSummary>>> {
    let store = state.store().await;
    store.check_access(actor, query.project)?;
    Ok(Json(store.list_labels(query.project)?))
}

/// Renames or recolours a label (ADR 0144). 404 if there is no such label, 400 for an
/// invalid name, 409 `label_exists` if another label of the project has the name, ignoring
/// ASCII case. A patch that changes nothing is 200 and announces nothing.
pub(crate) async fn update_label(
    writer: Writer,
    ApiPath(id): ApiPath<LabelId>,
    ApiJson(patch): ApiJson<UpdateLabel>,
) -> ApiResult<Json<Label>> {
    let edit = writer.update_label(id, &patch).await?;
    edit.label
        .map(Json)
        .ok_or_else(|| ApiError::Core(nudo_core::Error::not_found(nudo_core::Entity::Label, id)))
}

/// Deletes a label and takes it off every task, trashed ones included (404 if there is none).
pub(crate) async fn delete_label(
    writer: Writer,
    ApiPath(id): ApiPath<LabelId>,
) -> ApiResult<StatusCode> {
    writer.delete_label(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
