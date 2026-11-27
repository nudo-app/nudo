//! Label routes: list a project's labels. Labels are created and given to tasks through
//! the task routes (ADR 0029).

use axum::Json;
use axum::extract::State;
use nudo_core::api::LabelsQuery;
use nudo_core::model::LabelSummary;

use crate::AppState;
use crate::error::ApiResult;
use crate::extract::ApiQuery;

/// The labels of a project, by name, with their open tasks (404 if there is no such
/// project).
pub(crate) async fn list_labels(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<LabelsQuery>,
) -> ApiResult<Json<Vec<LabelSummary>>> {
    Ok(Json(state.store().await.list_labels(query.project)?))
}
