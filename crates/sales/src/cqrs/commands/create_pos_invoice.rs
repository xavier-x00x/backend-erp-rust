use crate::{
    domain::{
        pos_invoice::{NewInvoiceItem, PosInvoice, PosInvoiceItem},
        promotion_usage_log::PromotionUsageLog,
        sales_item_promotion::SalesItemPromotion,
    },
    ports::{
        PromotionConditionRepository, PromotionRepository, PromotionRewardRepository,
        PromotionTargetItemRepository, PromotionUsageLogRepository, SalesItemPromotionRepository,
        pos_invoice_repository::PosInvoiceRepository, pos_session_repository::PosSessionRepository,
        product_catalog_reader::ProductCatalogReader,
    },
};
use bigdecimal::{BigDecimal, RoundingMode, Signed, Zero};
use finance::{
    cqrs::commands::post_journal_entry::{
        JournalPostingLine, PostJournalEntryCommand, PostJournalEntryHandler,
    },
    ports::journal_posting_repository::JournalPostingRepository,
};
use inventory::{
    cqrs::commands::reduce_stock::{ReduceStockCommand, ReduceStockHandler},
    ports::stock_repository::StockRepository,
};
use shared::{error::AppError, uow::UnitOfWork};
use uuid::Uuid;

/// Kode akun kas, bank, dan pendapatan dari `0004_seed_core.sql`.
const CASH_ACCOUNT_CODE: &str = "1-1000";
const BANK_ACCOUNT_CODE: &str = "1-1100";
const SALES_REVENUE_ACCOUNT_CODE: &str = "4-1000";

/// Satu baris yang diminta klien. Harga diambil dari server.
pub struct PosInvoiceLineInput {
    pub product_id: Uuid,
    pub quantity: BigDecimal,
}

pub struct CreatePosInvoiceCommand {
    pub pos_session_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub server_user_id: Option<Uuid>,
    pub payment_method: Option<String>,
    pub discount_amount: BigDecimal,
    pub tax_amount: BigDecimal,
    pub items: Vec<PosInvoiceLineInput>,
}

pub struct CreatePosInvoiceHandler<'a> {
    session_repo: &'a dyn PosSessionRepository,
    invoice_repo: &'a dyn PosInvoiceRepository,
    price_reader: &'a dyn ProductCatalogReader,
    stock_repo: &'a dyn StockRepository,
    journal_repo: &'a dyn JournalPostingRepository,
    promotion_repo: &'a dyn PromotionRepository,
    condition_repo: &'a dyn PromotionConditionRepository,
    reward_repo: &'a dyn PromotionRewardRepository,
    target_item_repo: &'a dyn PromotionTargetItemRepository,
    usage_log_repo: &'a dyn PromotionUsageLogRepository,
    sales_item_promo_repo: &'a dyn SalesItemPromotionRepository,
}

impl<'a> CreatePosInvoiceHandler<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        session_repo: &'a dyn PosSessionRepository,
        invoice_repo: &'a dyn PosInvoiceRepository,
        price_reader: &'a dyn ProductCatalogReader,
        stock_repo: &'a dyn StockRepository,
        journal_repo: &'a dyn JournalPostingRepository,
        promotion_repo: &'a dyn PromotionRepository,
        condition_repo: &'a dyn PromotionConditionRepository,
        reward_repo: &'a dyn PromotionRewardRepository,
        target_item_repo: &'a dyn PromotionTargetItemRepository,
        usage_log_repo: &'a dyn PromotionUsageLogRepository,
        sales_item_promo_repo: &'a dyn SalesItemPromotionRepository,
    ) -> Self {
        Self {
            session_repo,
            invoice_repo,
            price_reader,
            stock_repo,
            journal_repo,
            promotion_repo,
            condition_repo,
            reward_repo,
            target_item_repo,
            usage_log_repo,
            sales_item_promo_repo,
        }
    }

    /// Membuat invoice POS dalam satu transaksi: cek sesi, hitung total,
    /// kurangi stok, simpan invoice, lalu posting jurnal.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: CreatePosInvoiceCommand,
    ) -> Result<(PosInvoice, Vec<PosInvoiceItem>), AppError> {
        let session = self
            .session_repo
            .find_by_id(cmd.pos_session_id)
            .await?
            .ok_or_else(|| AppError::not_found("sesi tidak ditemukan"))?;
        if session.status != crate::domain::pos_session::PosSessionStatus::Open {
            return Err(AppError::conflict("sesi sudah ditutup"));
        }

        let mut drafts = Vec::with_capacity(cmd.items.len());
        for item in cmd.items {
            let unit_price = self
                .price_reader
                .find_price(uow, item.product_id)
                .await?
                .ok_or_else(|| AppError::validation("produk tidak ditemukan"))?;
            drafts.push(NewInvoiceItem {
                product_id: item.product_id,
                quantity: item.quantity,
                unit_price,
            });
        }

        // Evaluasi promo aktif dan hitung diskon tambahan.
        let now = jiff::Timestamp::now();
        let mut promotion_discount = BigDecimal::from(0);
        let mut applied_promotions: Vec<(Uuid, Uuid, BigDecimal, BigDecimal)> = Vec::new();
        let subtotal: BigDecimal = drafts
            .iter()
            .map(|draft| &draft.unit_price * &draft.quantity)
            .sum();
        let eligible: Vec<_> = self
            .promotion_repo
            .list(None, 1000, 0)
            .await?
            .into_iter()
            .filter(|promotion| {
                promotion.is_active && promotion.start_date <= now && now <= promotion.end_date
            })
            .collect();
        let mut promotions = Vec::new();
        for promotion in eligible {
            if !self.conditions_met(&promotion, &drafts, &subtotal).await? {
                continue;
            }
            if self
                .customer_limit_reached(uow, &promotion, cmd.customer_id)
                .await?
            {
                continue;
            }
            promotions.push(promotion);
        }
        // Promo stackable boleh digabung. Promo non-stackable menghentikan
        // pencarian hanya setelah promo itu benar-benar memberi diskon.
        let mut stacking = false;
        for promotion in promotions {
            if stacking && !promotion.is_stackable {
                continue;
            }
            let rewards = self.reward_repo.list_by_promotion(promotion.id).await?;
            let max_rewards = promotion
                .max_applications
                .unwrap_or(if promotion.apply_multiple {
                    i32::MAX
                } else {
                    1
                });
            let target_items = self
                .target_item_repo
                .list_by_promotion(promotion.id)
                .await?;
            let mut promotion_used = false;
            let mut applied_rewards = 0;
            for reward in rewards {
                if applied_rewards >= max_rewards.max(1) {
                    break;
                }
                let applicable_drafts: Vec<&NewInvoiceItem> = drafts
                    .iter()
                    .filter(|draft| {
                        reward.target_id.is_none()
                            || reward.target_id == Some(draft.product_id)
                            || target_items.iter().any(|item| {
                                !item.is_condition && item.product_id == draft.product_id
                            })
                    })
                    .collect();
                let applicable_subtotal: BigDecimal = applicable_drafts
                    .iter()
                    .map(|draft| &draft.unit_price * &draft.quantity)
                    .sum();
                if applicable_subtotal.is_zero()
                    && reward.target_type
                        != crate::domain::promotion_reward::RewardTargetType::CartTotal
                {
                    continue;
                }
                let base = if reward.target_type
                    == crate::domain::promotion_reward::RewardTargetType::CartTotal
                {
                    subtotal.clone()
                } else {
                    applicable_subtotal.clone()
                };
                let discount = match reward.reward_type {
                    crate::domain::promotion_reward::RewardType::DiscountPct => {
                        &base * &reward.reward_value / BigDecimal::from(100)
                    }
                    crate::domain::promotion_reward::RewardType::DiscountFixed => {
                        reward.reward_value.clone()
                    }
                    crate::domain::promotion_reward::RewardType::FreeItem => {
                        // reward_value = jumlah unit gratis.
                        let mut remaining = reward.reward_value.clone();
                        let mut total = BigDecimal::from(0);
                        for draft in &applicable_drafts {
                            if !remaining.is_positive() {
                                break;
                            }
                            let qty = draft.quantity.clone();
                            let take = remaining.clone().min(qty);
                            total += &draft.unit_price * &take;
                            remaining -= &take;
                        }
                        total
                    }
                    crate::domain::promotion_reward::RewardType::SpecialPrice => {
                        // reward_value = harga khusus per unit.
                        let mut total = BigDecimal::from(0);
                        for draft in &applicable_drafts {
                            if draft.unit_price > reward.reward_value {
                                total +=
                                    (&draft.unit_price - &reward.reward_value) * &draft.quantity;
                            }
                        }
                        total
                    }
                };
                let discount = match &reward.max_discount_amount {
                    Some(max) => discount.min(max.clone()),
                    None => discount,
                };
                let discount = discount.with_scale_round(2, RoundingMode::HalfUp);
                if !discount.is_positive() {
                    continue;
                }
                promotion_discount += discount.clone();
                let product_id = applicable_drafts
                    .first()
                    .copied()
                    .or_else(|| drafts.first())
                    .map(|draft| draft.product_id)
                    .unwrap_or(Uuid::nil());
                applied_promotions.push((
                    promotion.id,
                    product_id,
                    discount.clone(),
                    promotion.supplier_funding_pct.clone(),
                ));
                promotion_used = true;
                applied_rewards += 1;
            }
            if promotion_used {
                self.usage_log_repo
                    .create(
                        uow,
                        &PromotionUsageLog::new(
                            promotion.id,
                            cmd.customer_id,
                            None,
                            time::OffsetDateTime::now_utc().date(),
                            1,
                        ),
                    )
                    .await?;
                let incremented = self
                    .promotion_repo
                    .increment_times_used(uow, promotion.id)
                    .await?;
                if !incremented {
                    return Err(AppError::validation("kuota promo habis"));
                }
                stacking = true;
                if !promotion.is_stackable {
                    break;
                }
            }
        }

        let mut total_discount = &cmd.discount_amount + &promotion_discount;
        if total_discount > subtotal {
            total_discount = subtotal.clone();
        }
        let (invoice, items) = PosInvoice::build(
            cmd.pos_session_id,
            cmd.customer_id,
            cmd.server_user_id,
            cmd.payment_method,
            total_discount,
            cmd.tax_amount,
            drafts,
        )
        .map_err(|err| AppError::validation(err.to_string()))?;

        for item in &items {
            let units = crate::stock_units::to_stock_units(&item.quantity)?;
            if units > 0 {
                ReduceStockHandler::new(self.stock_repo)
                    .handle(
                        uow,
                        ReduceStockCommand {
                            product_id: item.product_id,
                            quantity: units,
                        },
                    )
                    .await?;
            }
        }

        self.invoice_repo.create(uow, &invoice, &items).await?;

        for (promotion_id, product_id, discount, funding_pct) in &applied_promotions {
            if let Some(item) = items.iter().find(|item| item.product_id == *product_id) {
                let supplier_burden = (discount.clone() * funding_pct.clone()
                    / BigDecimal::from(100))
                .with_scale_round(2, RoundingMode::HalfUp);
                let store_burden = discount.clone() - supplier_burden.clone();
                self.sales_item_promo_repo
                    .create(
                        uow,
                        &SalesItemPromotion::new(
                            item.id,
                            *promotion_id,
                            discount.clone(),
                            store_burden,
                            supplier_burden,
                        ),
                    )
                    .await?;
            }
        }

        // Penjualan tunai menambah kas yang diharapkan saat sesi ditutup.
        if invoice.is_cash() {
            self.session_repo
                .add_expected_cash(uow, invoice.pos_session_id, &invoice.total_amount)
                .await?;
        }

        PostJournalEntryHandler::new(self.journal_repo)
            .handle(uow, journal_command(&invoice)?)
            .await?;

        Ok((invoice, items))
    }

    async fn conditions_met(
        &self,
        promotion: &crate::domain::promotion::Promotion,
        drafts: &[NewInvoiceItem],
        subtotal: &BigDecimal,
    ) -> Result<bool, AppError> {
        let conditions = self.condition_repo.list_by_promotion(promotion.id).await?;
        for condition in &conditions {
            let matching_qty: BigDecimal = drafts
                .iter()
                .filter(|draft| {
                    condition.target_id.is_none() || condition.target_id == Some(draft.product_id)
                })
                .map(|draft| draft.quantity.clone())
                .sum();
            match condition.condition_type {
                crate::domain::promotion_condition::ConditionType::MinQty
                    if condition.required_value > matching_qty =>
                {
                    return Ok(false);
                }
                crate::domain::promotion_condition::ConditionType::MinSpend
                    if subtotal < &condition.required_value =>
                {
                    return Ok(false);
                }
                _ => {}
            }
        }
        Ok(true)
    }

    async fn customer_limit_reached(
        &self,
        uow: &mut UnitOfWork<'_>,
        promotion: &crate::domain::promotion::Promotion,
        customer_id: Option<Uuid>,
    ) -> Result<bool, AppError> {
        let (Some(limit), Some(customer_id)) = (promotion.limit_per_customer, customer_id) else {
            return Ok(false);
        };
        self.promotion_repo.lock(uow, promotion.id).await?;
        let since = promotion
            .limit_reset_period
            .map(|_| time::OffsetDateTime::now_utc().date());
        let used = self
            .usage_log_repo
            .count_by_promotion_customer(uow, promotion.id, customer_id, since)
            .await?;
        Ok(used >= i64::from(limit))
    }
}

/// Jurnal penjualan: debit kas/bank, kredit pendapatan.
fn journal_command(invoice: &PosInvoice) -> Result<PostJournalEntryCommand, AppError> {
    let entry_date = invoice
        .created_at
        .in_tz("UTC")
        .map_err(|err| AppError::Internal(anyhow::Error::new(err)))?
        .date();
    let description = format!("Penjualan POS {}", invoice.id);
    let zero = BigDecimal::from(0);
    let debit_account = if invoice.is_cash() {
        CASH_ACCOUNT_CODE
    } else {
        BANK_ACCOUNT_CODE
    };

    Ok(PostJournalEntryCommand {
        reference_number: format!("POS-{}", invoice.id),
        description: Some(description.clone()),
        entry_date,
        notes: None,
        created_by: invoice.server_user_id,
        lines: vec![
            JournalPostingLine {
                account_code: debit_account.to_string(),
                debit: invoice.total_amount.clone(),
                credit: zero.clone(),
                description: Some(description.clone()),
            },
            JournalPostingLine {
                account_code: SALES_REVENUE_ACCOUNT_CODE.to_string(),
                debit: zero,
                credit: invoice.total_amount.clone(),
                description: Some(description),
            },
        ],
    })
}
