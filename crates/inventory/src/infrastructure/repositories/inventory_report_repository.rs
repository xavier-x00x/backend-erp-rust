use crate::{
    domain::inventory_report::*,
    domain::report_filter::{
        DeadStockFilter, LowStockFilter, StockMovementFilter, StockValuationFilter,
        UnfulfilledTransferFilter, paginate,
    },
    ports::inventory_report_repository::InventoryReportRepository,
};
use bigdecimal::BigDecimal;
use jiff::Timestamp;
use shared::{
    error::AppError,
    time_conv::{sql_to_ts, ts_to_sql},
};
use sqlx::MySqlPool;
use time::PrimitiveDateTime;
use uuid::Uuid;

pub struct SqlxInventoryReportRepository {
    pool: MySqlPool,
}

impl SqlxInventoryReportRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl InventoryReportRepository for SqlxInventoryReportRepository {
    async fn get_stock_valuation(
        &self,
        filter: &StockValuationFilter,
    ) -> Result<StockValuationReport, AppError> {
        #[derive(sqlx::FromRow)]
        struct Row {
            product_id: String,
            sku: Option<String>,
            product_name: Option<String>,
            category_name: Option<String>,
            quantity: BigDecimal,
            reserved_qty: BigDecimal,
            average_buy_price: BigDecimal,
        }

        let query = "SELECT inventory_stocks.warehouse_id, warehouses.name AS warehouse_name, \
             inventory_stocks.product_id, COALESCE(products.sku, '') AS sku, \
             COALESCE(products.name, 'Produk Persediaan') AS product_name, \
             COALESCE(categories.name, 'Umum') AS category_name, \
             inventory_stocks.quantity, inventory_stocks.reserved_qty, \
             inventory_stocks.average_buy_price \
             FROM inventory_stocks \
             JOIN warehouses ON warehouses.id = inventory_stocks.warehouse_id \
             LEFT JOIN products ON products.id = inventory_stocks.product_id \
             LEFT JOIN categories ON categories.id = products.category_id \
             WHERE (? IS NULL OR inventory_stocks.warehouse_id = ?) \
             AND (? IS NULL OR products.category_id = ?) \
             ORDER BY warehouses.name ASC, inventory_stocks.quantity DESC";

        let wh_str = filter.warehouse_id.map(|v| v.to_string());
        let cat_str = filter.category_id.map(|v| v.to_string());
        let rows = sqlx::query_as::<_, Row>(query)
            .bind(wh_str.clone())
            .bind(wh_str)
            .bind(cat_str.clone())
            .bind(cat_str)
            .fetch_all(&self.pool)
            .await?;

        let mut wh_name = "Semua Gudang & Toko".to_string();
        if let Some(wh) = filter.warehouse_id {
            let name: Option<String> =
                sqlx::query_scalar("SELECT name FROM warehouses WHERE id = ?")
                    .bind(wh.to_string())
                    .fetch_optional(&self.pool)
                    .await?;
            if let Some(n) = name {
                wh_name = n;
            }
        }

        let mut items = Vec::new();
        let mut total_qty = BigDecimal::from(0);
        let mut total_valuation = BigDecimal::from(0);

        for r in rows {
            let pid = Uuid::parse_str(&r.product_id).unwrap_or(Uuid::nil());
            let qty = r.quantity.clone();
            let reserved = r.reserved_qty.clone();
            let avail = &qty - &reserved;
            let asset = &qty * &r.average_buy_price;

            let status = if qty <= 0 {
                "OUT_OF_STOCK"
            } else if qty <= 10 {
                "LOW_STOCK"
            } else {
                "IN_STOCK"
            };

            if let Some(wanted) = &filter.stock_status
                && !wanted.is_empty()
                && !wanted.eq_ignore_ascii_case(status)
            {
                continue;
            }

            let sku = if r.sku.clone().unwrap_or_default().is_empty() {
                format!("PRD-{}", &r.product_id[..8])
            } else {
                r.sku.unwrap_or_default()
            };

            items.push(StockValuationItem {
                product_id: pid,
                sku,
                product_name: r
                    .product_name
                    .unwrap_or_else(|| "Produk Persediaan".to_string()),
                category_name: r.category_name.unwrap_or_else(|| "Umum".to_string()),
                uom_name: "PCS".to_string(),
                quantity: qty.clone(),
                reserved_qty: reserved,
                available_qty: avail,
                average_buy_price: r.average_buy_price.clone(),
                total_asset_value: asset.clone(),
                stock_status: status.to_string(),
            });

            total_qty = &total_qty + &qty;
            total_valuation = &total_valuation + &asset;
        }

        let total_sku_count = items.len() as i64;

        Ok(StockValuationReport {
            warehouse_id: filter.warehouse_id,
            warehouse_name: wh_name,
            as_of_date: Timestamp::now(),
            total_sku_count,
            total_quantity: total_qty,
            total_valuation,
            items: paginate(items, filter.limit, filter.offset),
        })
    }

    async fn get_stock_movement(
        &self,
        filter: &StockMovementFilter,
    ) -> Result<StockMovementReport, AppError> {
        let warehouse_id = filter.warehouse_id;
        let product_id = filter.product_id;
        let start_date = filter.start_date;
        let end_date = filter.end_date;

        let wh_name: String = sqlx::query_scalar("SELECT name FROM warehouses WHERE id = ?")
            .bind(warehouse_id.to_string())
            .fetch_optional(&self.pool)
            .await?
            .unwrap_or_else(|| "Gudang Utama".to_string());

        #[derive(sqlx::FromRow)]
        struct StockRow {
            quantity: BigDecimal,
            average_buy_price: BigDecimal,
        }
        let stock: Option<StockRow> = sqlx::query_as(
            "SELECT quantity, average_buy_price FROM inventory_stocks WHERE warehouse_id = ? AND product_id = ?",
        )
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        let current_qty = stock
            .as_ref()
            .map(|s| s.quantity.clone())
            .unwrap_or_else(|| BigDecimal::from(0));
        let current_avg = stock
            .as_ref()
            .map(|s| s.average_buy_price.clone())
            .unwrap_or_else(|| BigDecimal::from(0));

        #[derive(Clone)]
        struct RawMovement {
            date: Timestamp,
            mtype: String,
            doc_no: String,
            notes: String,
            in_qty: BigDecimal,
            out_qty: BigDecimal,
            unit_cost: BigDecimal,
        }

        let mut raw_moves: Vec<RawMovement> = Vec::new();

        // A. Pemusnahan barang (keluar). Tanggal bisnis dan status POSTED.
        #[derive(sqlx::FromRow)]
        struct Disp {
            disposal_number: Option<String>,
            disposal_date: PrimitiveDateTime,
            quantity: bigdecimal::BigDecimal,
            reason: String,
        }
        let disp_rows: Vec<Disp> = sqlx::query_as(
            "SELECT reference_number AS disposal_number, disposal_date, quantity, reason \
             FROM stock_disposals WHERE warehouse_id = ? AND product_id = ? \
             AND status = 'POSTED' AND disposal_date >= ? AND disposal_date <= ?",
        )
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .bind(ts_to_sql(start_date))
        .bind(ts_to_sql(end_date))
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();
        for d in disp_rows {
            let doc = d.disposal_number.clone().unwrap_or_default();
            let dt = sql_to_ts(d.disposal_date).unwrap_or(start_date);
            raw_moves.push(RawMovement {
                date: dt,
                mtype: "STOCK_DISPOSAL".to_string(),
                doc_no: doc,
                notes: format!("Pemusnahan: {}", d.reason),
                in_qty: BigDecimal::from(0),
                out_qty: d.quantity.clone(),
                unit_cost: BigDecimal::from(0),
            });
        }

        // B. Koreksi stok. Tanggal bisnis dan status POSTED.
        #[derive(sqlx::FromRow)]
        struct Adj {
            reference_number: Option<String>,
            adjustment_date: PrimitiveDateTime,
            quantity: bigdecimal::BigDecimal,
            reason: String,
        }
        let adj_rows: Vec<Adj> = sqlx::query_as(
            "SELECT reference_number, adjustment_date, quantity, reason \
             FROM stock_adjustments WHERE warehouse_id = ? AND product_id = ? \
             AND status = 'POSTED' AND adjustment_date >= ? AND adjustment_date <= ?",
        )
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .bind(ts_to_sql(start_date))
        .bind(ts_to_sql(end_date))
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();
        for a in adj_rows {
            let inq = if a.quantity > 0 {
                a.quantity.clone()
            } else {
                BigDecimal::from(0)
            };
            let outq = if a.quantity < 0 {
                -a.quantity.clone()
            } else {
                BigDecimal::from(0)
            };
            let doc = a.reference_number.clone().unwrap_or_default();
            let dt = sql_to_ts(a.adjustment_date).unwrap_or(start_date);
            raw_moves.push(RawMovement {
                date: dt,
                mtype: "STOCK_ADJUSTMENT".to_string(),
                doc_no: doc,
                notes: format!("Koreksi: {}", a.reason),
                in_qty: inq,
                out_qty: outq,
                unit_cost: BigDecimal::from(0),
            });
        }

        // C. Stok opname yang sudah diposting.
        #[derive(sqlx::FromRow)]
        struct Opn {
            opname_date: PrimitiveDateTime,
            variance: Option<bigdecimal::BigDecimal>,
        }
        let opn_rows: Vec<Opn> = sqlx::query_as(
            "SELECT opname_date, variance FROM stock_opnames \
             WHERE warehouse_id = ? AND product_id = ? AND status IN ('POSTED', 'approved') \
             AND opname_date >= ? AND opname_date <= ?",
        )
        .bind(warehouse_id.to_string())
        .bind(product_id.to_string())
        .bind(ts_to_sql(start_date))
        .bind(ts_to_sql(end_date))
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();
        for o in opn_rows {
            let diff = o
                .variance
                .clone()
                .unwrap_or_else(|| bigdecimal::BigDecimal::from(0));
            let (inq, outq, notes) = if diff > 0 {
                (
                    diff.clone(),
                    BigDecimal::from(0),
                    "Stok Opname (Selisih Lebih)".to_string(),
                )
            } else if diff < 0 {
                (
                    BigDecimal::from(0),
                    -diff.clone(),
                    "Stok Opname (Selisih Kurang)".to_string(),
                )
            } else {
                (
                    BigDecimal::from(0),
                    BigDecimal::from(0),
                    "Stok Opname Seimbang".to_string(),
                )
            };
            let dt = sql_to_ts(o.opname_date).unwrap_or(start_date);
            raw_moves.push(RawMovement {
                date: dt,
                mtype: "STOCK_OPNAME".to_string(),
                doc_no: String::new(),
                notes,
                in_qty: inq,
                out_qty: outq,
                unit_cost: BigDecimal::from(0),
            });
        }

        raw_moves.sort_by_key(|m| m.date);

        let mut total_in = BigDecimal::from(0);
        let mut total_out = BigDecimal::from(0);
        for m in &raw_moves {
            total_in = &total_in + &m.in_qty;
            total_out = &total_out + &m.out_qty;
        }

        let beg_qty_dec = current_qty - &total_in + &total_out;
        let beg_qty = if beg_qty_dec < 0 {
            BigDecimal::from(0)
        } else {
            beg_qty_dec
        };
        let beg_value = &beg_qty * &current_avg;

        let mut running_qty = beg_qty.clone();
        let mut lines = Vec::new();

        for m in &raw_moves {
            running_qty = &running_qty + &m.in_qty - &m.out_qty;
            let cost = if m.unit_cost == 0 {
                current_avg.clone()
            } else {
                m.unit_cost.clone()
            };

            lines.push(StockMovementLine {
                movement_date: m.date,
                movement_type: m.mtype.clone(),
                document_number: m.doc_no.clone(),
                notes: m.notes.clone(),
                in_qty: m.in_qty.clone(),
                out_qty: m.out_qty.clone(),
                unit_cost: cost.clone(),
                running_qty: running_qty.clone(),
                running_value: (&running_qty * &cost),
            });
        }

        if let Some(wanted) = &filter.movement_type
            && !wanted.is_empty()
        {
            lines.retain(|l| l.movement_type.eq_ignore_ascii_case(wanted));
        }
        if let Some(doc) = &filter.document_number
            && !doc.is_empty()
        {
            let needle = doc.to_lowercase();
            lines.retain(|l| l.document_number.to_lowercase().contains(&needle));
        }

        let ending_qty = running_qty;
        let ending_val = &ending_qty * &current_avg;

        Ok(StockMovementReport {
            warehouse_id,
            warehouse_name: wh_name,
            product_id,
            sku: format!("PRD-{}", &product_id.to_string()[..8]),
            product_name: "Item Persediaan".to_string(),
            start_date,
            end_date,
            beginning_qty: beg_qty,
            beginning_value: beg_value,
            total_incoming_qty: total_in,
            total_outgoing_qty: total_out,
            ending_qty,
            ending_average_cost: current_avg,
            ending_value: ending_val,
            movements: paginate(lines, filter.limit, filter.offset),
        })
    }

    async fn get_low_stock_alerts(
        &self,
        filter: &LowStockFilter,
    ) -> Result<Vec<LowStockAlertItem>, AppError> {
        if let Some(threshold) = &filter.threshold
            && *threshold <= 0
        {
            return Err(AppError::validation("threshold harus lebih dari nol"));
        }
        let limit = filter
            .threshold
            .clone()
            .unwrap_or_else(|| BigDecimal::from(10));
        let query = "SELECT inventory_stocks.warehouse_id, warehouses.name AS warehouse_name, \
             inventory_stocks.product_id, COALESCE(products.sku, '') AS sku, \
             COALESCE(products.name, 'Produk Persediaan') AS product_name, \
             COALESCE(categories.name, 'Umum') AS category_name, \
             inventory_stocks.quantity, inventory_stocks.average_buy_price \
             FROM inventory_stocks \
             JOIN warehouses ON warehouses.id = inventory_stocks.warehouse_id \
             LEFT JOIN products ON products.id = inventory_stocks.product_id \
             LEFT JOIN categories ON categories.id = products.category_id \
             WHERE inventory_stocks.quantity <= ? AND (? IS NULL OR inventory_stocks.warehouse_id = ?) \
             AND (? IS NULL OR products.category_id = ?) \
             AND (? IS NULL OR EXISTS (SELECT 1 FROM store_product_assortments spa \
                  WHERE spa.product_id = inventory_stocks.product_id \
                  AND spa.supply_source = ?)) \
             ORDER BY inventory_stocks.quantity ASC";

        #[derive(sqlx::FromRow)]
        struct Row {
            warehouse_id: String,
            warehouse_name: String,
            product_id: String,
            sku: Option<String>,
            product_name: Option<String>,
            category_name: Option<String>,
            quantity: BigDecimal,
            average_buy_price: BigDecimal,
        }

        let wh_str = filter.warehouse_id.map(|v| v.to_string());
        let cat_str = filter.category_id.map(|v| v.to_string());
        let rows = sqlx::query_as::<_, Row>(query)
            .bind(limit.clone())
            .bind(wh_str.clone())
            .bind(wh_str)
            .bind(cat_str.clone())
            .bind(cat_str)
            .bind(filter.supply_source.clone())
            .bind(filter.supply_source.clone())
            .fetch_all(&self.pool)
            .await?;

        let target_stock = BigDecimal::from(25);
        let mut results = Vec::new();
        for r in rows {
            let needed_raw = &target_stock - &r.quantity;
            let needed = if needed_raw < 0 {
                BigDecimal::from(0)
            } else {
                needed_raw
            };
            let est_cost = &needed * &r.average_buy_price;

            let sku = if r.sku.clone().unwrap_or_default().is_empty() {
                format!("PRD-{}", &r.product_id[..8])
            } else {
                r.sku.unwrap_or_default()
            };

            results.push(LowStockAlertItem {
                warehouse_id: Uuid::parse_str(&r.warehouse_id).unwrap_or(Uuid::nil()),
                warehouse_name: r.warehouse_name,
                product_id: Uuid::parse_str(&r.product_id).unwrap_or(Uuid::nil()),
                sku,
                product_name: r
                    .product_name
                    .unwrap_or_else(|| "Produk Persediaan".to_string()),
                category_name: r.category_name.unwrap_or_else(|| "Umum".to_string()),
                current_quantity: r.quantity.clone(),
                minimum_stock: limit.clone(),
                reorder_qty_needed: needed,
                average_buy_price: r.average_buy_price,
                estimated_reorder_cost: est_cost,
            });
        }
        Ok(results)
    }

    async fn get_unfulfilled_transfers(
        &self,
        filter: &UnfulfilledTransferFilter,
    ) -> Result<UnfulfilledTransferReport, AppError> {
        let source_warehouse_id = filter.source_warehouse_id;
        let destination_warehouse_id = filter.destination_warehouse_id;
        let start_date = filter.start_date;
        let end_date = filter.end_date;

        // DC shortage items
        let pquery = "SELECT stock_transfer_plannings.store_id, COALESCE(stores.name, 'Toko Cabang') AS store_name, \
             stock_transfer_plannings.product_id, stock_transfer_plannings.product_name, \
             stock_transfer_plannings.uom_code, stock_transfer_plannings.calculated_date, \
             stock_transfer_plannings.recommended_transfer_qty, stock_transfer_plannings.dc_available_stock, \
             stock_transfer_plannings.transfer_qty, stock_transfer_plannings.dc_deficit_qty, \
             stock_transfer_plannings.status \
             FROM stock_transfer_plannings \
             LEFT JOIN stores ON stores.id = stock_transfer_plannings.store_id \
             WHERE stock_transfer_plannings.calculated_date >= ? AND stock_transfer_plannings.calculated_date <= ? \
             AND (stock_transfer_plannings.recommended_transfer_qty > stock_transfer_plannings.transfer_qty \
             OR stock_transfer_plannings.dc_deficit_qty > 0 OR stock_transfer_plannings.status = 'IGNORED') \
             AND (? IS NULL OR stock_transfer_plannings.source_warehouse_id = ?) \
             AND (? IS NULL OR stock_transfer_plannings.destination_warehouse_id = ?) \
             AND (? IS NULL OR stock_transfer_plannings.store_id = ?) \
             AND (? IS NULL OR stock_transfer_plannings.product_id = ?) \
             AND (? IS NULL OR stock_transfer_plannings.status = ?) \
             ORDER BY stock_transfer_plannings.calculated_date DESC";

        #[derive(sqlx::FromRow)]
        struct PlanRow {
            store_id: String,
            store_name: String,
            product_id: String,
            product_name: String,
            uom_code: String,
            calculated_date: PrimitiveDateTime,
            recommended_transfer_qty: BigDecimal,
            dc_available_stock: BigDecimal,
            transfer_qty: BigDecimal,
            status: String,
        }

        let src_str = source_warehouse_id.map(|v| v.to_string());
        let dst_str = destination_warehouse_id.map(|v| v.to_string());
        let store_str = filter.store_id.map(|v| v.to_string());
        let product_str = filter.product_id.map(|v| v.to_string());
        let plan_rows = sqlx::query_as::<_, PlanRow>(pquery)
            .bind(ts_to_sql(start_date))
            .bind(ts_to_sql(end_date))
            .bind(src_str.clone())
            .bind(src_str)
            .bind(dst_str.clone())
            .bind(dst_str)
            .bind(store_str.clone())
            .bind(store_str)
            .bind(product_str.clone())
            .bind(product_str)
            .bind(filter.status.clone())
            .bind(filter.status.clone())
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default();

        let mut dc_items = Vec::new();
        let mut total_req = BigDecimal::from(0);
        let mut total_supplied = BigDecimal::from(0);
        let mut total_shortage = BigDecimal::from(0);

        for p in plan_rows {
            let shortage_raw = &p.recommended_transfer_qty - &p.transfer_qty;
            let shortage = if shortage_raw < 0 {
                BigDecimal::from(0)
            } else {
                shortage_raw
            };

            let service_level = if p.recommended_transfer_qty > 0 {
                (&p.transfer_qty / &p.recommended_transfer_qty * BigDecimal::from(100)).round(2)
            } else {
                BigDecimal::from(0)
            };

            let reason = if p.dc_available_stock <= 0 {
                "STOK_DC_KOSONG"
            } else if p.status == "IGNORED" {
                "ALOKASI_DITOLAK"
            } else {
                "STOK_DC_KURANG"
            };

            let code = format!("PRD-{}", &p.product_id[..8]);

            let calc_date = sql_to_ts(p.calculated_date).unwrap_or(start_date);

            dc_items.push(DCStockShortageItem {
                store_id: Uuid::parse_str(&p.store_id).unwrap_or(Uuid::nil()),
                store_name: p.store_name,
                product_id: Uuid::parse_str(&p.product_id).unwrap_or(Uuid::nil()),
                product_code: code,
                product_name: p.product_name,
                uom_code: p.uom_code,
                calculated_date: calc_date,
                qty_requested: p.recommended_transfer_qty.clone(),
                dc_available_stock: p.dc_available_stock,
                qty_supplied: p.transfer_qty.clone(),
                shortage_qty: shortage.clone(),
                service_level_pct: service_level,
                shortage_reason: reason.to_string(),
            });

            total_req = &total_req + &p.recommended_transfer_qty;
            total_supplied = &total_supplied + &p.transfer_qty;
            total_shortage = &total_shortage + &shortage;
        }

        let overall_service_level = if total_req > 0 {
            (&total_supplied / &total_req * BigDecimal::from(100)).round(2)
        } else {
            BigDecimal::from(0)
        };

        // In-transit transfers
        #[derive(sqlx::FromRow)]
        struct TransferRow {
            id: String,
            transfer_number: String,
            from_warehouse_id: String,
            to_warehouse_id: String,
            transfer_date: PrimitiveDateTime,
            shipped_at: Option<PrimitiveDateTime>,
            driver_name: Option<String>,
            vehicle_number: Option<String>,
        }
        let trows: Vec<TransferRow> = sqlx::query_as(
            "SELECT id, transfer_number, from_warehouse_id, to_warehouse_id, transfer_date, shipped_at, driver_name, vehicle_number \
             FROM stock_transfers WHERE status = 'SHIPPED'",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let now = Timestamp::now();
        let mut unreceived = Vec::new();
        let mut total_in_transit_qty = BigDecimal::from(0);

        for t in trows {
            if let Some(s) = source_warehouse_id
                && Uuid::parse_str(&t.from_warehouse_id).ok() != Some(s)
            {
                continue;
            }
            if let Some(d) = destination_warehouse_id
                && Uuid::parse_str(&t.to_warehouse_id).ok() != Some(d)
            {
                continue;
            }

            let from_name: String = sqlx::query_scalar("SELECT name FROM warehouses WHERE id = ?")
                .bind(&t.from_warehouse_id)
                .fetch_optional(&self.pool)
                .await?
                .unwrap_or_default();
            let to_name: String = sqlx::query_scalar("SELECT name FROM warehouses WHERE id = ?")
                .bind(&t.to_warehouse_id)
                .fetch_optional(&self.pool)
                .await?
                .unwrap_or_default();

            #[derive(sqlx::FromRow)]
            struct ItemRow {
                qty_sent: BigDecimal,
            }
            let items: Vec<ItemRow> =
                sqlx::query_as("SELECT qty_sent FROM stock_transfer_items WHERE transfer_id = ?")
                    .bind(&t.id)
                    .fetch_all(&self.pool)
                    .await
                    .unwrap_or_default();

            let mut qty_sent = BigDecimal::from(0);
            for it in &items {
                qty_sent = &qty_sent + &it.qty_sent;
            }

            // Filter produk: transfer dihitung hanya bila memuat produk itu.
            if let Some(wanted_product) = filter.product_id {
                let has_product: bool = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM stock_transfer_items WHERE transfer_id = ? AND product_id = ?",
                )
                .bind(&t.id)
                .bind(wanted_product.to_string())
                .fetch_one(&self.pool)
                .await
                .unwrap_or(0)
                    > 0;
                if !has_product {
                    continue;
                }
            }

            let shipped_at = t.shipped_at.map(|v| sql_to_ts(v).unwrap_or(now));
            let days_in_transit = if let Some(sa) = shipped_at {
                ((now.as_second() - sa.as_second()) / 86400).max(0)
            } else {
                let td = sql_to_ts(t.transfer_date).unwrap_or(now);
                ((now.as_second() - td.as_second()) / 86400).max(0)
            };

            let transfer_date = sql_to_ts(t.transfer_date).unwrap_or(now);

            unreceived.push(UnreceivedTransferItem {
                transfer_id: Uuid::parse_str(&t.id).unwrap_or(Uuid::nil()),
                transfer_number: t.transfer_number,
                from_warehouse_id: Uuid::parse_str(&t.from_warehouse_id).unwrap_or(Uuid::nil()),
                from_warehouse_name: from_name,
                to_warehouse_id: Uuid::parse_str(&t.to_warehouse_id).unwrap_or(Uuid::nil()),
                to_warehouse_name: to_name,
                transfer_date,
                shipped_at,
                days_in_transit,
                driver_name: t.driver_name.unwrap_or_else(|| "-".to_string()),
                vehicle_number: t.vehicle_number.unwrap_or_else(|| "-".to_string()),
                total_items: items.len() as i64,
                total_qty_sent: qty_sent.clone(),
            });

            total_in_transit_qty = &total_in_transit_qty + &qty_sent;
        }

        let total_shortage_events = dc_items.len() as i64;
        let total_in_transit_orders = unreceived.len() as i64;

        Ok(UnfulfilledTransferReport {
            source_warehouse_id,
            destination_warehouse_id,
            start_date,
            end_date,
            total_shortage_events,
            total_requested_qty: total_req,
            total_supplied_qty: total_supplied,
            total_shortage_qty: total_shortage,
            overall_service_level_pct: overall_service_level,
            dc_shortage_items: paginate(dc_items, filter.limit, filter.offset),
            total_in_transit_orders,
            total_in_transit_qty,
            unreceived_transfers: paginate(unreceived, filter.limit, filter.offset),
        })
    }

    async fn get_dead_stock_report(
        &self,
        filter: &DeadStockFilter,
    ) -> Result<DeadStockReport, AppError> {
        let days = if filter.inactive_days <= 0 {
            30
        } else {
            filter.inactive_days
        };

        let now = Timestamp::now();

        let query = "SELECT inventory_stocks.warehouse_id, warehouses.name AS warehouse_name,              inventory_stocks.product_id, COALESCE(products.sku, '') AS sku,              COALESCE(products.name, 'Produk') AS product_name,              COALESCE(categories.name, 'Umum') AS category_name,              inventory_stocks.quantity, inventory_stocks.average_buy_price              FROM inventory_stocks              JOIN warehouses ON warehouses.id = inventory_stocks.warehouse_id              LEFT JOIN products ON products.id = inventory_stocks.product_id              LEFT JOIN categories ON categories.id = products.category_id              WHERE inventory_stocks.quantity > 0              AND (? IS NULL OR inventory_stocks.warehouse_id = ?)              AND (? IS NULL OR products.category_id = ?)              AND (? IS NULL OR inventory_stocks.product_id = ?)";

        #[derive(sqlx::FromRow)]
        struct Row {
            warehouse_id: String,
            warehouse_name: String,
            product_id: String,
            sku: Option<String>,
            product_name: Option<String>,
            category_name: Option<String>,
            quantity: BigDecimal,
            average_buy_price: BigDecimal,
        }

        let wh_str = filter.warehouse_id.map(|v| v.to_string());
        let cat_str = filter.category_id.map(|v| v.to_string());
        let prod_str = filter.product_id.map(|v| v.to_string());
        let rows = sqlx::query_as::<_, Row>(query)
            .bind(wh_str.clone())
            .bind(wh_str)
            .bind(cat_str.clone())
            .bind(cat_str)
            .bind(prod_str.clone())
            .bind(prod_str)
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default();

        let wh_name = if filter.warehouse_id.is_some() && !rows.is_empty() {
            rows[0].warehouse_name.clone()
        } else {
            "Semua Gudang & Toko".to_string()
        };

        let mut items = Vec::new();
        let mut total_units = BigDecimal::from(0);
        let mut total_capital = BigDecimal::from(0);

        for r in rows {
            let pid = Uuid::parse_str(&r.product_id).unwrap_or(Uuid::nil());

            let cutoff_ts = Timestamp::from_second(now.as_second() - (days * 86400)).unwrap_or(now);
            #[derive(sqlx::FromRow)]
            struct StatRow2 {
                total_sold: Option<BigDecimal>,
                last_sold_date: Option<PrimitiveDateTime>,
            }
            let stat2: Option<StatRow2> = sqlx::query_as(
                "SELECT COALESCE(SUM(pos_invoice_items.quantity), 0) AS total_sold, \
                 MAX(pos_invoices.invoice_date) AS last_sold_date \
                 FROM pos_invoice_items \
                 JOIN pos_invoices ON pos_invoices.id = pos_invoice_items.pos_invoice_id \
                 WHERE pos_invoices.status IN ('PAID', 'COMPLETED') \
                 AND pos_invoice_items.product_id = ? \
                 AND pos_invoices.invoice_date >= ?",
            )
            .bind(&r.product_id)
            .bind(ts_to_sql(cutoff_ts))
            .fetch_optional(&self.pool)
            .await
            .unwrap_or(None);

            let total_sold = stat2
                .as_ref()
                .and_then(|s| s.total_sold.clone())
                .unwrap_or_else(|| BigDecimal::from(0));

            let mut last_sold: Option<Timestamp> = stat2
                .as_ref()
                .and_then(|s| s.last_sold_date)
                .map(|v| sql_to_ts(v).unwrap_or(now));
            if last_sold.is_none() {
                #[derive(sqlx::FromRow)]
                struct HistRow {
                    last_sold_date: Option<PrimitiveDateTime>,
                }
                let hist: Option<HistRow> = sqlx::query_as(
                    "SELECT MAX(pos_invoices.invoice_date) AS last_sold_date \
                     FROM pos_invoice_items \
                     JOIN pos_invoices ON pos_invoices.id = pos_invoice_items.pos_invoice_id \
                     WHERE pos_invoices.status IN ('PAID', 'COMPLETED') \
                     AND pos_invoice_items.product_id = ?",
                )
                .bind(&r.product_id)
                .fetch_optional(&self.pool)
                .await
                .unwrap_or(None);
                last_sold = hist
                    .and_then(|h| h.last_sold_date)
                    .map(|v| sql_to_ts(v).unwrap_or(now));
            }

            let days_inactive = if let Some(ls) = last_sold {
                let d = ((now.as_second() - ls.as_second()) / 86400).max(0);
                if d < 0 { 0 } else { d }
            } else {
                days
            };

            let class: String;
            let action: String;

            if total_sold == 0 {
                class = "DEAD_STOCK".to_string();
                if days_inactive >= 90 {
                    action = "CLEARANCE_SALE_OR_DISPOSAL".to_string();
                } else {
                    action = "DISCOUNT_PROMO".to_string();
                }
            } else {
                let daily_sales = &total_sold / BigDecimal::from(days);
                let days_of_inventory = if daily_sales > 0 {
                    &r.quantity / &daily_sales
                } else {
                    BigDecimal::from(0)
                };
                if days_of_inventory > 90 {
                    class = "SLOW_MOVING".to_string();
                    action = "BUNDLING_PROMO".to_string();
                } else {
                    continue;
                }
            }

            if filter.classification != "ALL"
                && !filter.classification.is_empty()
                && filter.classification != class
            {
                continue;
            }

            let tied_up = &r.quantity * &r.average_buy_price;
            let sku = if r.sku.clone().unwrap_or_default().is_empty() {
                format!("PRD-{}", &r.product_id[..8])
            } else {
                r.sku.unwrap_or_default()
            };

            items.push(DeadStockItem {
                warehouse_id: Uuid::parse_str(&r.warehouse_id).unwrap_or(Uuid::nil()),
                warehouse_name: r.warehouse_name.clone(),
                product_id: pid,
                sku,
                product_name: r
                    .product_name
                    .clone()
                    .unwrap_or_else(|| "Produk".to_string()),
                category_name: r
                    .category_name
                    .clone()
                    .unwrap_or_else(|| "Umum".to_string()),
                uom_name: "PCS".to_string(),
                current_quantity: r.quantity.clone(),
                average_buy_price: r.average_buy_price.clone(),
                tied_up_capital: tied_up.clone(),
                total_qty_sold_in_period: total_sold,
                last_sold_date: last_sold,
                days_inactive,
                classification: class,
                action_recommendation: action,
            });

            total_units = &total_units + &r.quantity;
            total_capital = &total_capital + &tied_up;
        }

        let total_dead_stock_skus = items.len() as i64;

        Ok(DeadStockReport {
            warehouse_id: filter.warehouse_id,
            warehouse_name: wh_name,
            inactive_days_threshold: days,
            as_of_date: now,
            total_dead_stock_skus,
            total_dead_stock_units: total_units,
            total_tied_up_capital: total_capital,
            items: paginate(items, filter.limit, filter.offset),
        })
    }
}
