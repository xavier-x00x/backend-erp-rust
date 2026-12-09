use bigdecimal::BigDecimal;
use jiff::Timestamp;
use jiff::civil::Date as CivilDate;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct MonthlyApBalance {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub month: CivilDate,
    pub total_amount: BigDecimal,
    pub paid_amount: BigDecimal,
    pub remaining_amount: BigDecimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl MonthlyApBalance {
    pub fn new(
        warehouse_id: Uuid,
        month: CivilDate,
        total_amount: BigDecimal,
        paid_amount: BigDecimal,
    ) -> Self {
        let remaining_amount = total_amount.clone() - paid_amount.clone();
        let now = Timestamp::now();
        Self {
            id: Uuid::now_v7(),
            warehouse_id,
            month,
            total_amount,
            paid_amount,
            remaining_amount,
            created_at: now,
            updated_at: now,
        }
    }
}
