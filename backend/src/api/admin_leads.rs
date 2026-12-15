use axum::{
    extract::{Extension, Path, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use sqlx::FromRow;

use crate::{auth::session::AdminIdentity, errors::ApiError, state::AppState};

#[derive(Debug, Serialize, FromRow)]
pub struct AdminLead {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub message: String,
    pub intent: Option<String>,
    pub listing: Option<String>,
    pub created_at: String,
    pub handled: bool,
    pub status: String,
}

async fn load_leads(state: &AppState) -> Result<Vec<AdminLead>, ApiError> {
    sqlx::query_as::<_, AdminLead>(
        r#"
        SELECT
            leads.id,
            leads.name,
            COALESCE(leads.email, '') AS email,
            leads.phone,
            leads.message,
            leads.intent,
            listings.title AS listing,
            to_char(leads.created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at,
            leads.handled_at IS NOT NULL AS handled,
            leads.inquiry_status AS status
        FROM leads
        LEFT JOIN listings ON listings.id = leads.listing_id
        ORDER BY leads.created_at DESC, leads.id DESC
        LIMIT 500
        "#,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not retrieve admin leads: {error}");
        ApiError::from(shared::error::DomainError::Storage(
            "Could not retrieve leads".to_owned(),
        ))
    })
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AdminEmailOutbox {
    pub id: i64,
    pub lead_id: i64,
    pub status: String,
    pub attempts: i32,
    pub max_attempts: i32,
    pub available_at: String,
    pub last_error: Option<String>,
}

pub async fn list_email_outbox(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
) -> Result<Json<Vec<AdminEmailOutbox>>, ApiError> {
    let rows = sqlx::query_as::<_, AdminEmailOutbox>(
        r#"
SELECT id, lead_id, status, attempts, max_attempts,
       to_char(available_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS available_at,
       last_error
FROM lead_email_outbox
ORDER BY created_at DESC, id DESC
LIMIT 500
"#,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not load email outbox: {error}");
        shared::error::DomainError::Storage("Could not load email outbox".to_owned())
    })?;
    Ok(Json(rows))
}

pub async fn retry_email_outbox(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    if id <= 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    let result = sqlx::query(
        "UPDATE lead_email_outbox SET status='pending', available_at=NOW(), attempts=0, locked_at=NULL, last_error=NULL WHERE id=$1",
    )
    .bind(id)
    .execute(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not retry email outbox row: {error}");
        shared::error::DomainError::Storage("Could not retry email".to_owned())
    })?;
    if result.rows_affected() == 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_admin_leads(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
) -> Result<Json<Vec<AdminLead>>, ApiError> {
    Ok(Json(load_leads(&state).await?))
}

pub async fn mark_lead_handled(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    if id <= 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }

    let updated =
        sqlx::query(
            "UPDATE leads SET inquiry_status = 'contacted', handled_at = COALESCE(handled_at, NOW()) WHERE id = $1",
        )
            .bind(id)
            .execute(&state.db)
            .await
            .map_err(|error| {
                tracing::error!("Could not mark lead handled: {error}");
                shared::error::DomainError::Storage("Could not update lead".to_owned())
            })?;
    if updated.rows_affected() == 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, serde::Deserialize)]
pub struct UpdateLeadStatus {
    pub status: String,
}

pub async fn update_lead_status(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateLeadStatus>,
) -> Result<StatusCode, ApiError> {
    if id <= 0
        || !matches!(
            input.status.as_str(),
            "new" | "contacted" | "in_progress" | "closed"
        )
    {
        return Err(shared::error::DomainError::Validation(
            "Choose a valid inquiry status".to_owned(),
        )
        .into());
    }

    let mark_contacted = input.status != "new";
    let updated = sqlx::query(
        r#"
UPDATE leads
SET inquiry_status = $1,
    handled_at = CASE WHEN $2 THEN COALESCE(handled_at, NOW()) ELSE NULL END
WHERE id = $3
"#,
    )
    .bind(input.status)
    .bind(mark_contacted)
    .bind(id)
    .execute(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not update inquiry status: {error}");
        shared::error::DomainError::Storage("Could not update inquiry status".to_owned())
    })?;
    if updated.rows_affected() == 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    Ok(StatusCode::NO_CONTENT)
}

fn csv_field(value: &str) -> String {
    let safe_value =
        if value.trim_start().chars().next().is_some_and(|character| {
            matches!(character, '=' | '+' | '-' | '@' | '\t' | '\r' | '\n')
        }) {
            format!("'{value}")
        } else {
            value.to_owned()
        };
    format!("\"{}\"", safe_value.replace('"', "\"\""))
}

pub async fn export_leads_csv(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
) -> Result<Response, ApiError> {
    let mut csv = String::from("created_at,name,email,phone,message,intent,listing,handled\r\n");
    for lead in load_leads(&state).await? {
        let fields = [
            lead.created_at,
            lead.name,
            lead.email,
            lead.phone.unwrap_or_default(),
            lead.message,
            lead.intent.unwrap_or_default(),
            lead.listing.unwrap_or_default(),
            lead.handled.to_string(),
        ];
        csv.push_str(
            &fields
                .iter()
                .map(|field| csv_field(field))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push_str("\r\n");
    }

    let mut response = csv.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"ahmadi-residences-leads.csv\""),
    );
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::csv_field;

    #[test]
    fn csv_escapes_quotes() {
        assert_eq!(csv_field("a,\"b"), "\"a,\"\"b\"");
    }

    #[test]
    fn csv_neutralizes_spreadsheet_formulas() {
        assert_eq!(csv_field(" =1+1"), "\"' =1+1\"");
    }
}
