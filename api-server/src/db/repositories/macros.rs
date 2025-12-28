/// Macro to implement hard delete methods for a repository
///
/// This generates both single and bulk hard delete methods.
///
/// # Example
/// ```
/// impl_soft_delete!(ProductRepository, "products");
/// ```
#[macro_export]
macro_rules! impl_soft_delete {
    ($repo:ty, $table:literal) => {
        impl $repo {
            /// Delete record (hard delete - permanently removes from database)
            pub async fn delete(pool: &sqlx::PgPool, id: i64) -> Result<(), sqlx::Error> {
                let sql = format!("DELETE FROM {} WHERE id = $1", $table);
                sqlx::query(&sql)
                    .bind(id)
                    .execute(pool)
                    .await?;
                Ok(())
            }

            /// Bulk delete records (hard delete - permanently removes from database)
            pub async fn delete_bulk(
                pool: &sqlx::PgPool,
                ids: &[i64],
            ) -> Result<(), sqlx::Error> {
                let sql = format!("DELETE FROM {} WHERE id = ANY($1)", $table);
                sqlx::query(&sql)
                    .bind(ids)
                    .execute(pool)
                    .await?;
                Ok(())
            }
        }
    };
}
