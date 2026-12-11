use crate::domain::sales_item_promotion::SalesItemPromotion;
use crate::infrastructure::models::SalesItemPromotionRow;
use crate::ports::SalesItemPromotionRepository;
use shared::{error::AppError, uow::UnitOfWork};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxSalesItemPromotionRepository {
    pool: MySqlPool,
}

impl SqlxSalesItemPromotionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    fn to_record(&self, row: SalesItemPromotionRow) -> Result<SalesItemPromotion, AppError> {
        let id = Uuid::parse_str(&row.id)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("id sales item promo tidak valid")))?;
        let pos_invoice_item_id = Uuid::parse_str(&row.pos_invoice_item_id).map_err(|_| {
            AppError::Internal(anyhow::anyhow!(
                "pos_invoice_item_id sales item promo tidak valid"
            ))
        })?;
        let promotion_id = Uuid::parse_str(&row.promotion_id).map_err(|_| {
            AppError::Internal(anyhow::anyhow!("promotion_id sales item promo tidak valid"))
        })?;

        Ok(SalesItemPromotion {
            id,
            pos_invoice_item_id,
            promotion_id,
            discount_amount: row.discount_amount,
            store_burden: row.store_burden,
            supplier_burden: row.supplier_burden,
        })
    }
}

#[async_trait::async_trait]
impl SalesItemPromotionRepository for SqlxSalesItemPromotionRepository {
    async fn list_by_item(
        &self,
        pos_invoice_item_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError> {
        let rows = sqlx::query_as::<_, SalesItemPromotionRow>(
            "SELECT id, pos_invoice_item_id, promotion_id, discount_amount, store_burden, supplier_burden \
             FROM sales_item_promotions WHERE pos_invoice_item_id = ?",
        )
        .bind(pos_invoice_item_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|row| self.to_record(row)).collect()
    }

    async fn list_by_promotion(
        &self,
        promotion_id: Uuid,
    ) -> Result<Vec<SalesItemPromotion>, AppError> {
        let rows = sqlx::query_as::<_, SalesItemPromotionRow>(
            "SELECT id, pos_invoice_item_id, promotion_id, discount_amount, store_burden, supplier_burden \
             FROM sales_item_promotions WHERE promotion_id = ?",
        )
        .bind(promotion_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|row| self.to_record(row)).collect()
    }

    async fn create(
        &self,
        uow: &mut UnitOfWork<'_>,
        record: &SalesItemPromotion,
    ) -> Result<(), AppError> {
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
        .execute(uow.conn())
        .await
        .map_err(|err| {
            shared::error::map_foreign_key_violation(err, "item invoice atau promo tidak ditemukan")
        })?;
        Ok(())
    }
}
