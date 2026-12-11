use crate::domain::sales_item_promotion::SalesItemPromotion;
use crate::ports::SalesItemPromotionRepository;
use bigdecimal::BigDecimal;
use shared::error::AppError;
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxSalesItemPromotionRepository {
    pool: MySqlPool,
}

impl SqlxSalesItemPromotionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl SalesItemPromotionRepository for SqlxSalesItemPromotionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<SalesItemPromotion>, AppError> {
        let row = sqlx::query_as::<_, (String, String, String, BigDecimal, BigDecimal, BigDecimal)>(
            "SELECT id, pos_invoice_item_id, promotion_id, discount_amount, store_burden, supplier_burden \
             FROM sales_item_promotions WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| SalesItemPromotion {
            id: Uuid::parse_str(&r.0).unwrap_or_default(),
            pos_invoice_item_id: Uuid::parse_str(&r.1).unwrap_or_default(),
            promotion_id: Uuid::parse_str(&r.2).unwrap_or_default(),
            discount_amount: r.3,
            store_burden: r.4,
            supplier_burden: r.5,
        }))
    }

    async fn list_by_item(
        &self,
        pos_invoice_item_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError> {
        let rows = sqlx::query_as::<_, (String, String, String, BigDecimal, BigDecimal, BigDecimal)>(
            "SELECT id, pos_invoice_item_id, promotion_id, discount_amount, store_burden, supplier_burden \
             FROM sales_item_promotions WHERE pos_invoice_item_id = ?",
        )
        .bind(pos_invoice_item_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| SalesItemPromotion {
                id: Uuid::parse_str(&r.0).unwrap_or_default(),
                pos_invoice_item_id: Uuid::parse_str(&r.1).unwrap_or_default(),
                promotion_id: Uuid::parse_str(&r.2).unwrap_or_default(),
                discount_amount: r.3,
                store_burden: r.4,
                supplier_burden: r.5,
            })
            .collect())
    }

    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError> {
        let rows = sqlx::query_as::<_, (String, String, String, BigDecimal, BigDecimal, BigDecimal)>(
            "SELECT id, pos_invoice_item_id, promotion_id, discount_amount, store_burden, supplier_burden \
             FROM sales_item_promotions WHERE promotion_id = ?",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| SalesItemPromotion {
                id: Uuid::parse_str(&r.0).unwrap_or_default(),
                pos_invoice_item_id: Uuid::parse_str(&r.1).unwrap_or_default(),
                promotion_id: Uuid::parse_str(&r.2).unwrap_or_default(),
                discount_amount: r.3,
                store_burden: r.4,
                supplier_burden: r.5,
            })
            .collect())
    }

    async fn create(&self, record: &SalesItemPromotion) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO sales_item_promotions (id, pos_invoice_item_id, promotion_id, discount_amount, store_burden, supplier_burden) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(record.id.to_string())
        .bind(record.pos_invoice_item_id.to_string())
        .bind(record.promotion_id.to_string())
        .bind(&record.discount_amount)
        .bind(&record.store_burden)
        .bind(&record.supplier_burden)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
