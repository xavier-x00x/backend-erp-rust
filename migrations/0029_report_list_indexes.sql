-- Indeks untuk filter daftar rencana dan surat jalan.
CREATE INDEX idx_pp_status_date ON production_plans (status, calculated_date);
CREATE INDEX idx_pp_date ON production_plans (calculated_date);

CREATE INDEX idx_stp_status_date ON stock_transfer_plannings (status, calculated_date);

CREATE INDEX idx_st_status_date ON stock_transfers (status, transfer_date);
CREATE INDEX idx_st_from_date ON stock_transfers (from_warehouse_id, transfer_date);
CREATE INDEX idx_st_to_date ON stock_transfers (to_warehouse_id, transfer_date);
