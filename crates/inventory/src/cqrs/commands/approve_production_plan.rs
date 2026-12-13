use crate::{
    domain::{
        production_batch::{ProductionBatch, ProductionBatchOutput},
        production_plan::ProductionPlan,
    },
    ports::{
        production_batch_repository::ProductionBatchRepository,
        production_plan_repository::ProductionPlanRepository,
    },
};
use jiff::Timestamp;
use shared::{error::AppError, uow::UnitOfWork};
use std::collections::BTreeMap;
use system::ports::number_sequence_repository::NumberSequenceRepository;
use uuid::Uuid;

pub struct ApproveProductionPlanCommand {
    pub plan_ids: Vec<Uuid>,
    pub user_id: Option<Uuid>,
}

pub struct ApproveProductionPlanHandler<'a> {
    plan_repo: &'a dyn ProductionPlanRepository,
    batch_repo: &'a dyn ProductionBatchRepository,
    number_seq_repo: &'a dyn NumberSequenceRepository,
}

impl<'a> ApproveProductionPlanHandler<'a> {
    pub fn new(
        plan_repo: &'a dyn ProductionPlanRepository,
        batch_repo: &'a dyn ProductionBatchRepository,
        number_seq_repo: &'a dyn NumberSequenceRepository,
    ) -> Self {
        Self {
            plan_repo,
            batch_repo,
            number_seq_repo,
        }
    }

    /// Setujui rencana dalam satu transaksi.
    ///
    /// Rencana digabung per gudang dan work center, lalu menjadi satu batch
    /// dengan beberapa output. Baris rencana dikunci, jadi approve kedua kali
    /// tidak membuat batch baru.
    pub async fn handle(
        &self,
        uow: &mut UnitOfWork<'_>,
        cmd: ApproveProductionPlanCommand,
    ) -> Result<Vec<Uuid>, AppError> {
        let plans = self
            .plan_repo
            .find_by_ids_for_update(uow, &cmd.plan_ids)
            .await?;
        if plans.is_empty() {
            return Err(AppError::not_found("rencana produksi tidak ditemukan"));
        }
        let pending: Vec<ProductionPlan> = plans
            .into_iter()
            .filter(|p| p.status == "PENDING")
            .collect();
        if pending.is_empty() {
            return Err(AppError::conflict(
                "tidak ada rencana produksi yang menunggu",
            ));
        }

        let mut groups: BTreeMap<(Uuid, Uuid), Vec<ProductionPlan>> = BTreeMap::new();
        for plan in pending {
            groups
                .entry((plan.warehouse_id, plan.work_center_id))
                .or_default()
                .push(plan);
        }

        let now = Timestamp::now();
        let period = now.strftime("%y%m").to_string();
        let mut batch_ids = Vec::new();

        for ((warehouse_id, work_center_id), items) in groups {
            let mut outputs = Vec::with_capacity(items.len());
            for item in &items {
                if item.produce_qty <= 0 {
                    return Err(AppError::validation(
                        "kuantitas rencana produksi harus lebih dari nol",
                    ));
                }
                outputs.push(ProductionBatchOutput {
                    id: Uuid::nil(),
                    batch_id: Uuid::nil(),
                    product_id: item.product_id,
                    product_name: item.product_name.clone(),
                    planned_qty: item.produce_qty.clone(),
                    actual_qty: item.produce_qty.clone(),
                    uom_id: item.uom_id,
                    uom_code: item.uom_code.clone(),
                });
            }

            let seq = self
                .number_seq_repo
                .next_number(uow, "PRD", &period)
                .await
                .unwrap_or(0);
            let batch_number = if seq > 0 {
                format!("PRD/{}/{:05}", period, seq)
            } else {
                format!("PRD/{}/{}", period, &Uuid::now_v7().to_string()[..8])
            };

            let notes = format!("Dibuat dari rencana produksi ({} item)", items.len());
            let batch = ProductionBatch::new_with_outputs(
                batch_number,
                warehouse_id,
                work_center_id,
                Some(notes),
                outputs,
                now,
            )
            .map_err(|e| AppError::validation(e.to_string()))?;

            self.batch_repo.create_in_uow(uow, &batch).await?;

            for mut plan in items {
                plan.approve(cmd.user_id, batch.id, now)
                    .map_err(|e| AppError::conflict(e.to_string()))?;
                self.plan_repo.update_in_uow(uow, &plan).await?;
            }

            batch_ids.push(batch.id);
        }

        Ok(batch_ids)
    }
}
