use sqlx::PgPool;
use uuid::Uuid;

pub async fn insert_qr_code(
    pool: &PgPool,
    id: Uuid,
    code: &str,
    destination_url: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO qr_codes (id, code, destination_url) VALUES ($1, $2, $3)",
    )
    .bind(id)
    .bind(code)
    .bind(destination_url)
    .execute(pool)
    .await
    .map(|_| ())
}

pub async fn fetch_qr_destination(
    pool: &PgPool,
    code: &str,
) -> Result<Option<String>, sqlx::Error> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT destination_url FROM qr_codes WHERE code = $1 AND status = 'active'")
            .bind(code)
            .fetch_optional(pool)
            .await?;

    Ok(row.map(|(url,)| url))
}

pub async fn insert_qr_event(
    pool: &PgPool,
    code: &str,
    ip_hash: Option<&str>,
    user_agent: Option<&str>,
    referer: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO qr_events_raw (code, ip_hash, user_agent, referer) VALUES ($1, $2, $3, $4)",
    )
    .bind(code)
    .bind(ip_hash)
    .bind(user_agent)
    .bind(referer)
    .execute(pool)
    .await
    .map(|_| ())
}
