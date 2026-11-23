//! Links images were rehosted from, see `file_source_urls`.

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::Result;

/// Record that `file_id` was rehosted from `url`; a known link is kept as is.
pub async fn record(pool: &PgPool, file_id: &str, url: &str, user_id: Uuid) -> Result<()> {
    sqlx::query!(
        "insert into file_source_urls (file_id, url, user_id) values ($1, $2, $3)
         on conflict do nothing",
        file_id,
        url,
        user_id,
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Links `file_id` was rehosted from, oldest first: all of them for an admin,
/// the caller's own otherwise.
pub async fn for_file(
    pool: &PgPool,
    file_id: &str,
    user_id: Uuid,
    is_admin: bool,
) -> Result<Vec<String>> {
    Ok(sqlx::query_scalar!(
        "select url from file_source_urls
         where file_id = $1 and ($3 or user_id = $2)
         order by created_at",
        file_id,
        user_id,
        is_admin,
    )
    .fetch_all(pool)
    .await?)
}
