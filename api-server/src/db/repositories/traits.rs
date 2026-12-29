use sqlx::{PgPool, Postgres, QueryBuilder};

/// Trait for repositories that support searching and filtering
pub trait SearchableRepository {
    /// The model type this repository works with
    type Model: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin;

    /// Get the table name for queries
    fn table_name() -> &'static str;

    /// Get the list of searchable columns
    fn searchable_columns() -> &'static [&'static str];

    /// Find records with search and pagination
    #[allow(async_fn_in_trait)]
    async fn find_with_filter(
        pool: &PgPool,
        page: i64,
        page_size: i64,
        search: Option<String>,
        search_key: Option<String>,
        sort_by: Option<String>,
        sort_order: Option<i32>,
    ) -> Result<(Vec<Self::Model>, i64), sqlx::Error> {
        let table = Self::table_name();
        let columns = Self::searchable_columns();

        let mut query_builder: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("SELECT * FROM {} WHERE is_active = true", table));
        let mut count_builder: QueryBuilder<Postgres> = QueryBuilder::new(format!(
            "SELECT COUNT(*) FROM {} WHERE is_active = true",
            table
        ));

        if let Some(s) = search
            && !s.is_empty()
        {
            let key = search_key.unwrap_or_else(|| "all".to_string());

            if key == "all" {
                // Multi-column search
                Self::apply_multi_column_search(&mut query_builder, &s, columns);
                Self::apply_multi_column_search(&mut count_builder, &s, columns);
            } else {
                // Single column search
                Self::apply_single_column_search(&mut query_builder, &s, &key, columns);
                Self::apply_single_column_search(&mut count_builder, &s, &key, columns);
            }
        }

        // Get total count
        let total: i64 = count_builder.build_query_scalar().fetch_one(pool).await?;

        let field = sort_by.as_deref().filter(|field| {
            columns.contains(field) || matches!(*field, "id" | "created_at" | "updated_at")
        });
        let direction = if field.is_some() && sort_order == Some(1) {
            "ASC"
        } else {
            "DESC"
        };
        query_builder
            .push(" ORDER BY ")
            .push(field.unwrap_or("created_at"))
            .push(" ")
            .push(direction)
            .push(", id DESC");

        if page > 0 && page_size > 0 {
            let offset = (page - 1) * page_size;
            query_builder.push(" LIMIT ");
            query_builder.push_bind(page_size);
            query_builder.push(" OFFSET ");
            query_builder.push_bind(offset);
        }

        let items = query_builder
            .build_query_as::<Self::Model>()
            .fetch_all(pool)
            .await?;

        Ok((items, total))
    }

    /// Apply multi-column ILIKE search
    fn apply_multi_column_search(
        builder: &mut QueryBuilder<Postgres>,
        search: &str,
        columns: &[&str],
    ) {
        let term = format!("%{}%", search);
        builder.push(" AND (");

        for (i, col) in columns.iter().enumerate() {
            if i > 0 {
                builder.push(" OR ");
            }
            builder.push(format!("{} ILIKE ", col));
            builder.push_bind(term.clone());
        }

        builder.push(")");
    }

    /// Apply single-column ILIKE search
    fn apply_single_column_search(
        builder: &mut QueryBuilder<Postgres>,
        search: &str,
        key: &str,
        allowed_columns: &[&str],
    ) {
        // Use first column as fallback if key is invalid
        let col = if let Some(col) = allowed_columns.iter().find(|&&col| col == key) {
            *col
        } else {
            allowed_columns[0]
        };

        builder.push(format!(" AND {} ILIKE ", col));
        builder.push_bind(format!("%{}%", search));
    }
}
