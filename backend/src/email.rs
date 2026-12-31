use std::{error::Error, time::Duration};

use lettre::{
    message::{Mailbox, Message},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Tokio1Executor,
};
use sqlx::{FromRow, PgPool};
use tracing::{error, info, warn};

use crate::config::SmtpConfig;

#[derive(Debug, FromRow)]
struct PendingEmail {
    id: i64,
    lead_id: i64,
    attempts: i32,

    max_attempts: i32,
}

#[derive(Debug, FromRow)]
struct LeadEmail {
    name: String,
    email: Option<String>,
    phone: String,
    message: String,
    consent_given: bool,
    consent_text: String,
    intent: Option<String>,
    listing_id: Option<i64>,
    listing_title: Option<String>,
    listing_address: Option<String>,
    listing_city: Option<String>,
}

pub async fn run_worker(pool: PgPool, config: SmtpConfig) {
    let mailer = match AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host) {
        Ok(builder) => builder
            .port(config.port)
            .credentials(Credentials::new(
                config.username.clone(),
                config.password.clone(),
            ))
            .build(),
        Err(error) => {
            error!(%error, "SMTP transport could not be initialized; email delivery is disabled");
            return;
        }
    };

    info!(recipient = %config.recipient, "Contact email delivery worker started");
    loop {
        match claim_next(&pool).await {
            Ok(Some(job)) => match load_lead(&pool, job.lead_id).await {
                Ok(Some(lead)) => match send_email(&mailer, &config, lead).await {
                    Ok(()) => {
                        if let Err(error) = mark_sent(&pool, job.id).await {
                            error!(outbox_id = job.id, %error, "Could not mark contact email as sent");
                        } else {
                            info!(outbox_id = job.id, "Contact email delivered");
                        }
                    }
                    Err(error) => {
                        let error_details = error.to_string();
                        warn!(
                            outbox_id = job.id,
                            attempts = job.attempts,
                            recipient = %config.recipient,
                            error = %error_details,
                            "Contact email delivery failed; it will be retried"
                        );
                        if let Err(error) = schedule_retry(
                            &pool,
                            job.id,
                            job.attempts,
                            job.max_attempts,
                            &error_details,
                        )
                        .await
                        {
                            error!(outbox_id = job.id, %error, "Could not schedule contact email retry");
                        }
                    }
                },
                Ok(None) => {
                    warn!(
                        outbox_id = job.id,
                        "Inquiry for contact email was not found; it will be retried"
                    );
                    if let Err(error) = schedule_retry(
                        &pool,
                        job.id,
                        job.attempts,
                        job.max_attempts,
                        "Inquiry referenced by email queue was not found",
                    )
                    .await
                    {
                        error!(outbox_id = job.id, %error, "Could not schedule contact email retry");
                    }
                }
                Err(error) => {
                    warn!(
                        outbox_id = job.id,
                        error = %error,
                        "Could not load inquiry for contact email; it will be retried"
                    );
                    if let Err(error) = schedule_retry(
                        &pool,
                        job.id,
                        job.attempts,
                        job.max_attempts,
                        &error.to_string(),
                    )
                    .await
                    {
                        error!(outbox_id = job.id, %error, "Could not schedule contact email retry");
                    }
                }
            },
            Ok(None) => tokio::time::sleep(Duration::from_secs(5)).await,
            Err(error) => {
                error!(%error, "Contact email queue lookup failed");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

async fn claim_next(pool: &PgPool) -> Result<Option<PendingEmail>, sqlx::Error> {
    sqlx::query_as(
        r#"
WITH candidate AS (
    SELECT id
    FROM lead_email_outbox
    WHERE (status = 'pending' AND available_at <= NOW())
       OR (status = 'sending' AND locked_at < NOW() - INTERVAL '5 minutes')
    ORDER BY id
    FOR UPDATE SKIP LOCKED
    LIMIT 1
)
UPDATE lead_email_outbox AS outbox
SET status = 'sending',
    locked_at = NOW(),
    attempts = outbox.attempts + 1
FROM candidate
WHERE outbox.id = candidate.id
RETURNING outbox.id, outbox.lead_id, outbox.attempts, outbox.max_attempts
"#,
    )
    .fetch_optional(pool)
    .await
}

async fn load_lead(pool: &PgPool, lead_id: i64) -> Result<Option<LeadEmail>, sqlx::Error> {
    sqlx::query_as(
        r#"
SELECT leads.name,
       leads.email,
       leads.phone,
       leads.message,
       leads.consent_given,
       leads.consent_text,
       leads.intent,
       leads.listing_id,
       listings.title AS listing_title,
       listings.address AS listing_address,
       listings.city AS listing_city
FROM leads
LEFT JOIN listings ON listings.id = leads.listing_id
WHERE leads.id = $1
"#,
    )
    .bind(lead_id)
    .fetch_optional(pool)
    .await
}

async fn send_email(
    mailer: &AsyncSmtpTransport<Tokio1Executor>,
    config: &SmtpConfig,
    lead: LeadEmail,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let from: Mailbox = config.from.parse()?;
    let to: Mailbox = config.recipient.parse()?;
    let email_for_body = lead.email.as_deref().unwrap_or("Not provided");
    let property = match (
        lead.listing_id,
        lead.listing_title.as_deref(),
        lead.listing_address.as_deref(),
        lead.listing_city.as_deref(),
    ) {
        (Some(id), Some(title), Some(address), Some(city)) => {
            format!("Property #{id}: {title}\n{address}, {city}")
        }
        (Some(id), Some(title), _, _) => format!("Property #{id}: {title}"),
        (Some(id), _, _, _) => format!("Property #{id}"),
        _ => "No specific property".to_owned(),
    };
    let intent = lead.intent.as_deref().unwrap_or("Not specified");
    let phone = if lead.phone.is_empty() {
        "Not provided"
    } else {
        &lead.phone
    };
    let body = format!(
        "A new inquiry was submitted through the Najaf Ahmadi Homes website.\n\n\
         Name: {}\nEmail: {}\nPhone: {}\nInquiry type: {}\nProperty: {}\nConsent recorded: {}\nConsent notice: {}\n\n\
         Message:\n{}\n",
        lead.name,
        email_for_body,
        phone,
        intent,
        property,
        if lead.consent_given { "Yes" } else { "No" },
        lead.consent_text,
        lead.message
    );
    let mut builder = Message::builder().from(from).to(to);
    if let Some(email) = lead.email.as_deref() {
        builder = builder.reply_to(Mailbox::new(Some(lead.name.clone()), email.parse()?));
    }
    let message = builder.subject("New website inquiry").body(body)?;

    mailer.send(message).await?;
    Ok(())
}

async fn mark_sent(pool: &PgPool, outbox_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
UPDATE lead_email_outbox
SET status = 'sent', sent_at = NOW(), locked_at = NULL, last_error = NULL
WHERE id = $1
"#,
    )
    .bind(outbox_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn schedule_retry(
    pool: &PgPool,
    outbox_id: i64,
    attempts: i32,
    max_attempts: i32,
    last_error: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
UPDATE lead_email_outbox
SET status = CASE WHEN $2 >= $3 THEN 'failed' ELSE 'pending' END,
    available_at = CASE WHEN $2 >= $3 THEN available_at ELSE NOW() + (
        LEAST(3600, (30 * power(2, LEAST(attempts, 7)))::INTEGER) * INTERVAL '1 second'
    ) END,
    locked_at = NULL,
    last_error = $4
WHERE id = $1
"#,
    )
    .bind(outbox_id)
    .bind(attempts)
    .bind(max_attempts)
    .bind(last_error)
    .execute(pool)
    .await?;
    Ok(())
}
