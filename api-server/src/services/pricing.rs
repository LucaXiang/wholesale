use crate::db::models::{
    Customer, DetailedPriceCalculationResult, DetailedPricingRuleInfo, ModifierType,
    PriceCalculationResult, PricingRuleInfo, Product, ProductUnit,
};
use crate::db::repositories::{
    CustomerRepository, PricingRuleRepository, ProductRepository, ProductUnitRepository,
    ProductUnitTagRepository, TierPriceRepository,
};
use rust_decimal::Decimal;
use sqlx::PgPool;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PricingError {
    #[error("Product unit not found: {0}")]
    ProductUnitNotFound(i64),

    #[error("Product not found: {0}")]
    ProductNotFound(i64),

    #[error("Customer not found: {0}")]
    CustomerNotFound(i64),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Invalid quantity: {0}")]
    InvalidQuantity(i32),
}

/// Pricing calculation engine
pub struct PricingEngine;

impl PricingEngine {
    pub async fn calculate_price(
        pool: &PgPool,
        product_unit_id: i64,
        quantity: i32,
        customer_id: Option<i64>,
    ) -> Result<PriceCalculationResult, PricingError> {
        Self::calculate_cart_prices(pool, vec![(product_unit_id, quantity)], customer_id)
            .await?
            .pop()
            .ok_or(PricingError::ProductUnitNotFound(product_unit_id))
    }

    /// Calculate price with FULL DETAILS (SLOW - for debugging/management)
    ///
    /// Returns ALL matching rules, calculation steps, and detailed audit trail.
    /// Use this when you need transparency for:
    /// - Customer service (explain pricing)
    /// - Price rule management (verify configuration)
    /// - Debugging price calculations
    ///
    /// # Performance
    /// - Collects all matching rules (could be 100+)
    /// - Builds detailed calculation steps
    ///
    /// # Use cases
    /// - Price management UI
    /// - Customer service tools
    /// - Debugging/testing
    pub async fn calculate_price_detailed(
        pool: &PgPool,
        product_unit_id: i64,
        quantity: i32,
        customer_id: Option<i64>,
    ) -> Result<DetailedPriceCalculationResult, PricingError> {
        // Validate quantity
        if quantity <= 0 {
            return Err(PricingError::InvalidQuantity(quantity));
        }

        let mut calculation_steps = Vec::new();

        // 1. Fetch product unit with product info
        let (product_unit, product) =
            Self::fetch_product_unit_with_product(pool, product_unit_id).await?;

        // 2. Calculate base price
        let base_price =
            product.price * product_unit.conversion_factor * product_unit.price_multiplier;
        calculation_steps.push(format!(
            "基础价格: {} × {} × {} = {}",
            product.price,
            product_unit.conversion_factor,
            product_unit.price_multiplier,
            base_price
        ));

        // 3. Check for tier pricing
        let tier_price =
            TierPriceRepository::find_applicable_tier(pool, product_unit_id, quantity).await?;
        let effective_base_price = if let Some(ref tier) = tier_price {
            calculation_steps.push(format!(
                "阶梯价格: {}+ 件 → {}",
                tier.min_quantity, tier.price
            ));
            tier.price
        } else {
            calculation_steps.push("无适用的阶梯价格".to_string());
            base_price
        };

        // 4. Find ALL applicable pricing rules
        let applicable_rules = if let Some(cid) = customer_id {
            let customer = Self::fetch_customer(pool, cid).await?;
            let tag_ids = Self::fetch_product_unit_tags(pool, product_unit_id).await?;

            calculation_steps.push(format!(
                "客户: {} (分组: {:?})",
                cid, customer.customer_group_id
            ));

            PricingRuleRepository::find_applicable_rules(
                pool,
                Some(cid),
                customer.customer_group_id,
                product.id,
                product.category_id,
                &tag_ids,
            )
            .await?
        } else {
            calculation_steps.push("无客户 - 跳过定价规则".to_string());
            vec![]
        };

        // 5. Process ALL matched rules (this is the expensive part)
        let (final_price, applied_rule, all_matched_rules, overridden_count) =
            if !applicable_rules.is_empty() {
                calculation_steps.push(format!("找到 {} 条匹配规则:", applicable_rules.len()));

                // Convert ALL rules to detailed info
                let all_rules: Vec<DetailedPricingRuleInfo> = applicable_rules
                    .iter()
                    .enumerate()
                    .map(|(index, r)| {
                        let is_winning = index == 0;
                        let result_price = if is_winning {
                            Some(r.apply_modifier(effective_base_price))
                        } else {
                            None
                        };

                        let status = if is_winning {
                            "✓ 已应用"
                        } else {
                            "✗ 未应用"
                        };
                        let modifier_type_cn = match r.modifier_type {
                            ModifierType::Percentage => "百分比",
                            ModifierType::FixedAmount => "固定金额",
                        };
                        calculation_steps.push(format!(
                            "  {} [优先级{}] {} - {} {}{}",
                            status,
                            r.priority,
                            r.name,
                            modifier_type_cn,
                            r.modifier_value,
                            if r.modifier_type == ModifierType::Percentage {
                                "%"
                            } else {
                                " €"
                            }
                        ));

                        DetailedPricingRuleInfo {
                            id: r.id,
                            name: r.name.clone(),
                            description: r.description.clone(),
                            priority: r.priority,
                            target_type: r.target_type,
                            target_id: r.target_id,
                            scope: r.scope,
                            scope_id: r.scope_id,
                            modifier_type: r.modifier_type,
                            modifier_value: r.modifier_value,
                            is_applied: is_winning,
                            result_price,
                        }
                    })
                    .collect();

                let price_after_rule = applicable_rules[0].apply_modifier(effective_base_price);
                let applied = Some(PricingRuleInfo {
                    id: applicable_rules[0].id,
                    name: applicable_rules[0].name.clone(),
                    priority: applicable_rules[0].priority,
                    modifier_type: applicable_rules[0].modifier_type,
                    modifier_value: applicable_rules[0].modifier_value,
                });
                let overridden = all_rules.len() - 1;

                (price_after_rule, applied, all_rules, overridden)
            } else {
                calculation_steps.push("无匹配规则".to_string());
                (effective_base_price, None, vec![], 0)
            };

        Ok(DetailedPriceCalculationResult {
            final_price: final_price.round_dp(2),
            base_price,
            tier_price: tier_price.map(|t| t.price),
            all_matched_rules,
            applied_rule,
            overridden_count,
            calculation_steps,
        })
    }

    /// One snapshot for the whole cart. Ordinality preserves duplicate lines and input order.
    pub async fn calculate_cart_prices<'a>(
        db: impl sqlx::PgExecutor<'a>,
        items: Vec<(i64, i32)>,
        customer_id: Option<i64>,
    ) -> Result<Vec<PriceCalculationResult>, PricingError> {
        if let Some((_, qty)) = items.iter().find(|(_, qty)| *qty <= 0) {
            return Err(PricingError::InvalidQuantity(*qty));
        }
        let (ids, quantities): (Vec<_>, Vec<_>) = items.into_iter().unzip();
        let rows=sqlx::query!(r#"
            SELECT item.unit_id AS "unit_id!", c.id AS "customer_id?",
                p.price*u.conversion_factor*u.price_multiplier AS "base?",
                get_tier_price(u.id,item.qty) AS "tier?",
                r.id AS "rule_id?", r.name AS "name?", r.priority AS "priority?",
                r.modifier_type AS "kind?: ModifierType",r.modifier_value AS "value?"
            FROM unnest($1::bigint[],$2::integer[]) WITH ORDINALITY AS item(unit_id,qty,position)
            LEFT JOIN product_units u ON u.id=item.unit_id AND u.is_active AND u.is_salable
            LEFT JOIN products p ON p.id=u.product_id AND p.is_active
            LEFT JOIN customers c ON c.id=$3 AND c.is_active
            LEFT JOIN LATERAL (
                SELECT * FROM get_applicable_pricing_rules(c.id,c.customer_group_id,p.id,p.category_id,
                    ARRAY(SELECT t.id FROM product_unit_tags ut JOIN tags t ON t.id=ut.tag_id
                        WHERE ut.product_unit_id=u.id AND t.is_active))
                WHERE c.id IS NOT NULL
                ORDER BY priority DESC, created_at DESC, id DESC LIMIT 1
            ) r ON true
            ORDER BY item.position
        "#,&ids,&quantities,customer_id).fetch_all(db).await?;
        rows.into_iter()
            .map(|row| {
                if let Some(id) = customer_id
                    && row.customer_id.is_none()
                {
                    return Err(PricingError::CustomerNotFound(id));
                }
                let base_price = row
                    .base
                    .ok_or(PricingError::ProductUnitNotFound(row.unit_id))?;
                let applied_rule = match (row.rule_id, row.name, row.priority, row.kind, row.value)
                {
                    (
                        Some(id),
                        Some(name),
                        Some(priority),
                        Some(modifier_type),
                        Some(modifier_value),
                    ) => Some(PricingRuleInfo {
                        id,
                        name,
                        priority,
                        modifier_type,
                        modifier_value,
                    }),
                    _ => None,
                };
                let effective = row.tier.unwrap_or(base_price);
                let final_price = applied_rule.as_ref().map_or(effective, |rule| {
                    rule.modifier_type.apply(effective, rule.modifier_value)
                });
                Ok(PriceCalculationResult {
                    base_price,
                    applied_rule,
                    tier_price: row.tier,
                    final_price: final_price.round_dp(2),
                })
            })
            .collect()
    }

    /// Calculate price and return only the final price (simplest version)
    pub async fn calculate_price_simple(
        pool: &PgPool,
        product_unit_id: i64,
        quantity: i32,
        customer_id: Option<i64>,
    ) -> Result<Decimal, PricingError> {
        let result = Self::calculate_price(pool, product_unit_id, quantity, customer_id).await?;
        Ok(result.final_price)
    }

    // ==================== Helper Methods ====================

    async fn fetch_product_unit_with_product(
        pool: &PgPool,
        product_unit_id: i64,
    ) -> Result<(ProductUnit, Product), PricingError> {
        let product_unit = ProductUnitRepository::find_by_id(pool, product_unit_id)
            .await?
            .filter(|u| u.is_active && u.is_salable)
            .ok_or(PricingError::ProductUnitNotFound(product_unit_id))?;

        let product = ProductRepository::find_by_id(pool, product_unit.product_id)
            .await?
            .filter(|p| p.is_active)
            .ok_or(PricingError::ProductNotFound(product_unit.product_id))?;

        Ok((product_unit, product))
    }

    async fn fetch_customer(pool: &PgPool, customer_id: i64) -> Result<Customer, PricingError> {
        CustomerRepository::find_by_id(pool, customer_id)
            .await?
            .filter(|c| c.is_active)
            .ok_or(PricingError::CustomerNotFound(customer_id))
    }

    async fn fetch_product_unit_tags(
        pool: &PgPool,
        product_unit_id: i64,
    ) -> Result<Vec<i64>, PricingError> {
        let tags =
            ProductUnitTagRepository::find_tags_by_product_unit(pool, product_unit_id).await?;
        Ok(tags.into_iter().map(|t| t.id).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn invalid_quantities_are_rejected_before_fetching_prices() {
        let pool = PgPool::connect_lazy("postgres://localhost/unused").unwrap();
        for quantity in [-1, 0] {
            assert!(
                matches!(PricingEngine::calculate_price(&pool, 1, quantity, None).await, Err(PricingError::InvalidQuantity(n)) if n == quantity)
            );
        }
    }
}
