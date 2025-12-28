use crate::db::models::{ProductUnitTag, Tag};
use sqlx::PgPool;

pub struct ProductUnitTagRepository;

impl ProductUnitTagRepository {
    /// Get all tags for a product unit
    pub async fn find_tags_by_product_unit(
        pool: &PgPool,
        product_unit_id: i64,
    ) -> Result<Vec<Tag>, sqlx::Error> {
        sqlx::query_as!(
            Tag,
            r#"
            SELECT t.id, t.name, t.color, t.is_system, t.is_active, t.created_at, t.updated_at
            FROM tags t
            INNER JOIN product_unit_tags put ON t.id = put.tag_id
            WHERE put.product_unit_id = $1 AND t.is_active = true
            ORDER BY t.name ASC
            "#,
            product_unit_id
        )
        .fetch_all(pool)
        .await
    }

    /// Get all product unit IDs that have a specific tag
    pub async fn find_product_units_by_tag(
        pool: &PgPool,
        tag_id: i64,
    ) -> Result<Vec<i64>, sqlx::Error> {
        let records = sqlx::query!(
            r#"
            SELECT product_unit_id
            FROM product_unit_tags
            WHERE tag_id = $1
            "#,
            tag_id
        )
        .fetch_all(pool)
        .await?;

        Ok(records.into_iter().map(|r| r.product_unit_id).collect())
    }

    /// Add tag to product unit
    pub async fn add_tag(
        pool: &PgPool,
        product_unit_id: i64,
        tag_id: i64,
    ) -> Result<ProductUnitTag, sqlx::Error> {
        sqlx::query_as!(
            ProductUnitTag,
            r#"
            INSERT INTO product_unit_tags (product_unit_id, tag_id)
            VALUES ($1, $2)
            ON CONFLICT (product_unit_id, tag_id) DO NOTHING
            RETURNING product_unit_id, tag_id, created_at
            "#,
            product_unit_id,
            tag_id
        )
        .fetch_one(pool)
        .await
    }

    /// Remove tag from product unit
    pub async fn remove_tag(
        pool: &PgPool,
        product_unit_id: i64,
        tag_id: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "DELETE FROM product_unit_tags WHERE product_unit_id = $1 AND tag_id = $2",
            product_unit_id,
            tag_id
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    /// Set tags for product unit (replace all existing)
    pub async fn set_tags(
        pool: &PgPool,
        product_unit_id: i64,
        tag_ids: &[i64],
    ) -> Result<(), sqlx::Error> {
        let mut tx = pool.begin().await?;

        // Remove all existing tags
        sqlx::query!(
            "DELETE FROM product_unit_tags WHERE product_unit_id = $1",
            product_unit_id
        )
        .execute(&mut *tx)
        .await?;

        // Add new tags
        for tag_id in tag_ids {
            sqlx::query!(
                "INSERT INTO product_unit_tags (product_unit_id, tag_id) VALUES ($1, $2)",
                product_unit_id,
                tag_id
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    /// Remove all tags from product unit
    pub async fn clear_tags(pool: &PgPool, product_unit_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "DELETE FROM product_unit_tags WHERE product_unit_id = $1",
            product_unit_id
        )
        .execute(pool)
        .await?;
        Ok(())
    }
}
