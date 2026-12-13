-- Rust lama membuat invoice POS dengan status 'open'. Go memakai 'PAID'.
-- Invoice yang tidak di-void berarti sudah dibayar, jadi statusnya disamakan.
UPDATE pos_invoices SET status = 'PAID' WHERE status = 'open';
