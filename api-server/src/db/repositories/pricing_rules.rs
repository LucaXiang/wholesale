use crate::db::models::{ModifierType, PricingRule, Scope, TargetType};
use crate::db::repositories::SearchableRepository;
use crate::impl_soft_delete;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgPool, QueryBuilder};

pub struct PricingRuleCreateArgs<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub target_type: TargetType,
    pub target_id: i64,
    pub scope: Scope,
    pub scope_id: Option<i64>,
    pub modifier_type: ModifierType,
    pub modifier_value: Decimal,
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_until: Option<DateTime<Utc>>,
}

pub struct PricingRuleUpdateArgs<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub target_type: Option<TargetType>,
    pub target_id: Option<i64>,
    pub scope: Option<Scope>,
    pub scope_id: Option<Option<i64>>,
    pub modifier_type: Option<ModifierType>,
    pub modifier_value: Option<Decimal>,
    pub valid_from: Option<Option<DateTime<Utc>>>,
    pub valid_until: Option<Option<DateTime<Utc>>>,
    pub is_active: Option<bool>,
}

pub struct PricingRuleRepository;

// Implement SearchableRepository trait
impl SearchableRepository for PricingRuleRepository {
    type Model = PricingRule;

    fn table_name() -> &'static str {
        "pricing_rules"
    }

    fn searchable_columns() -> &'static [&'static str] {
        &["name", "description"]
    }
}

impl PricingRuleRepository {
    /// Get all active pricing rules
    pub async fn find_all(pool: &PgPool) -> Result<Vec<PricingRule>, sqlx::Error> {
        sqlx::query_as!(
            PricingRule,
            r#"
            SELECT
                id,
                name,
                description,
                target_type as "target_type: TargetType",
                target_id,
                scope as "scope: Scope",
                scope_id,
                modifier_type as "modifier_type: ModifierType",
                modifier_value,
                valid_from,
                valid_until,
                priority,
                is_active,
                created_at,
                updated_at
            FROM pricing_rules
            WHERE is_active = true
            ORDER BY priority DESC, created_at DESC
            "#
        )
        .fetch_all(pool)
        .await
    }

    /// Get pricing rule by ID
    pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<PricingRule>, sqlx::Error> {
        sqlx::query_as!(
            PricingRule,
            r#"
            SELECT
                id,
                name,
                description,
                target_type as "target_type: TargetType",
                target_id,
                scope as "scope: Scope",
                scope_id,
                modifier_type as "modifier_type: ModifierType",
                modifier_value,
                valid_from,
                valid_until,
                priority,
                is_active,
                created_at,
                updated_at
            FROM pricing_rules
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(pool)
        .await
    }

    /// Get all applicable rules for a customer/group + product combination
    /// Returns rules sorted by priority (highest first), then by created_at (newest first)
    pub async fn find_applicable_rules(
        pool: &PgPool,
        customer_id: Option<i64>,
        customer_group_id: Option<i64>,
        product_id: i64,
        category_id: i64,
        tag_ids: &[i64],
    ) -> Result<Vec<PricingRule>, sqlx::Error> {
        sqlx::query_as!(
            PricingRule,
            r#"
            SELECT
                id,
                name,
                description,
                target_type as "target_type: TargetType",
                target_id,
                scope as "scope: Scope",
                scope_id,
                modifier_type as "modifier_type: ModifierType",
                modifier_value,
                valid_from,
                valid_until,
                priority,
                is_active,
                created_at,
                updated_at
            FROM pricing_rules
            WHERE is_active = true
              -- Time range check
              AND (valid_from IS NULL OR valid_from <= NOW())
              AND (valid_until IS NULL OR valid_until >= NOW())
              -- Target matching: customer or customer group
              AND (
                  (target_type = 'CUSTOMER' AND target_id = $1) OR
                  (target_type = 'GROUP' AND target_id = $2)
              )
              -- Scope matching: global, category, tag, or product
              AND (
                  scope = 'GLOBAL' OR
                  (scope = 'CATEGORY' AND scope_id = $3) OR
                  (scope = 'TAG' AND scope_id = ANY($4)) OR
                  (scope = 'PRODUCT' AND scope_id = $5)
              )
            ORDER BY priority DESC, created_at DESC
            "#,
            customer_id,
            customer_group_id,
            category_id,
            tag_ids,
            product_id
        )
        .fetch_all(pool)
        .await
    }

    /// Get rules by target (customer or group)
    pub async fn find_by_target(
        pool: &PgPool,
        target_type: TargetType,
        target_id: i64,
    ) -> Result<Vec<PricingRule>, sqlx::Error> {
        sqlx::query_as!(
            PricingRule,
            r#"
            SELECT
                id,
                name,
                description,
                target_type as "target_type: TargetType",
                target_id,
                scope as "scope: Scope",
                scope_id,
                modifier_type as "modifier_type: ModifierType",
                modifier_value,
                valid_from,
                valid_until,
                priority,
                is_active,
                created_at,
                updated_at
            FROM pricing_rules
            WHERE target_type = $1 AND target_id = $2 AND is_active = true
            ORDER BY priority DESC
            "#,
            target_type as TargetType,
            target_id
        )
        .fetch_all(pool)
        .await
    }

    /// Get rules by scope (global, category, tag, product)
    pub async fn find_by_scope(
        pool: &PgPool,
        scope: Scope,
        scope_id: Option<i64>,
    ) -> Result<Vec<PricingRule>, sqlx::Error> {
        sqlx::query_as!(
            PricingRule,
            r#"
            SELECT
                id,
                name,
                description,
                target_type as "target_type: TargetType",
                target_id,
                scope as "scope: Scope",
                scope_id,
                modifier_type as "modifier_type: ModifierType",
                modifier_value,
                valid_from,
                valid_until,
                priority,
                is_active,
                created_at,
                updated_at
            FROM pricing_rules
            WHERE scope = $1 AND scope_id = $2 AND is_active = true
            ORDER BY priority DESC
            "#,
            scope as Scope,
            scope_id
        )
        .fetch_all(pool)
        .await
    }

    /// Create new pricing rule
    /// Note: Priority is automatically calculated by database trigger
    pub async fn create(
        pool: &PgPool,
        args: PricingRuleCreateArgs<'_>,
    ) -> Result<PricingRule, sqlx::Error> {
        sqlx::query_as!(
            PricingRule,
            r#"
            INSERT INTO pricing_rules (
                name, description, target_type, target_id,
                scope, scope_id, modifier_type, modifier_value,
                valid_from, valid_until
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING
                id,
                name,
                description,
                target_type as "target_type: TargetType",
                target_id,
                scope as "scope: Scope",
                scope_id,
                modifier_type as "modifier_type: ModifierType",
                modifier_value,
                valid_from,
                valid_until,
                priority,
                is_active,
                created_at,
                updated_at
            "#,
            args.name,
            args.description,
            args.target_type as TargetType,
            args.target_id,
            args.scope as Scope,
            args.scope_id,
            args.modifier_type as ModifierType,
            args.modifier_value,
            args.valid_from,
            args.valid_until
        )
        .fetch_one(pool)
        .await
    }

    /// Update pricing rule
    /// Note: Priority is automatically recalculated if target_type or scope changes
    pub async fn update(
        pool: &PgPool,
        id: i64,
        args: PricingRuleUpdateArgs<'_>,
    ) -> Result<PricingRule, sqlx::Error> {
        // Handle Option<Option<>> fields
        let scope_id = args.scope_id.flatten();
        let valid_from = args.valid_from.flatten();
        let valid_until = args.valid_until.flatten();

        sqlx::query_as!(
            PricingRule,
            r#"
            UPDATE pricing_rules
            SET
                name = COALESCE($1, name),
                description = COALESCE($2, description),
                target_type = COALESCE($3::target_type_enum, target_type),
                target_id = COALESCE($4, target_id),
                scope = COALESCE($5::scope_enum, scope),
                scope_id = CASE WHEN $6::boolean THEN $7 ELSE scope_id END,
                modifier_type = COALESCE($8::modifier_type_enum, modifier_type),
                modifier_value = COALESCE($9, modifier_value),
                valid_from = CASE WHEN $10::boolean THEN $11 ELSE valid_from END,
                valid_until = CASE WHEN $12::boolean THEN $13 ELSE valid_until END,
                is_active = COALESCE($14, is_active)
            WHERE id = $15
            RETURNING
                id,
                name,
                description,
                target_type as "target_type: TargetType",
                target_id,
                scope as "scope: Scope",
                scope_id,
                modifier_type as "modifier_type: ModifierType",
                modifier_value,
                valid_from,
                valid_until,
                priority,
                is_active,
                created_at,
                updated_at
            "#,
            args.name,
            args.description,
            args.target_type as Option<TargetType>,
            args.target_id,
            args.scope as Option<Scope>,
            args.scope_id.is_some(),
            scope_id,
            args.modifier_type as Option<ModifierType>,
            args.modifier_value,
            args.valid_from.is_some(),
            valid_from,
            args.valid_until.is_some(),
            valid_until,
            args.is_active,
            id
        )
        .fetch_one(pool)
        .await
    }

    /// Bulk create pricing rules
    pub async fn create_bulk(
        pool: &PgPool,
        rules: Vec<PricingRuleCreateArgs<'_>>,
    ) -> Result<Vec<PricingRule>, sqlx::Error> {
        let mut query_builder: QueryBuilder<sqlx::Postgres> = QueryBuilder::new(
            "INSERT INTO pricing_rules (name, description, target_type, target_id, scope, scope_id, modifier_type, modifier_value, valid_from, valid_until) "
        );

        query_builder.push_values(rules, |mut b, rule| {
            b.push_bind(rule.name)
                .push_bind(rule.description)
                .push_bind(rule.target_type)
                .push_bind(rule.target_id)
                .push_bind(rule.scope)
                .push_bind(rule.scope_id)
                .push_bind(rule.modifier_type)
                .push_bind(rule.modifier_value)
                .push_bind(rule.valid_from)
                .push_bind(rule.valid_until);
        });

        query_builder.push(" RETURNING *");

        query_builder
            .build_query_as::<PricingRule>()
            .fetch_all(pool)
            .await
    }

}

// Implement hard delete methods using macro
impl_soft_delete!(PricingRuleRepository, "pricing_rules");
