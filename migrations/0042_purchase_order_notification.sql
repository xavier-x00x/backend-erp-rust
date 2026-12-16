-- Kolom notifikasi purchase order (EMAIL/WHATSAPP) dan status pengiriman.
ALTER TABLE purchase_orders
    ADD COLUMN notification_method VARCHAR(20) NOT NULL DEFAULT 'EMAIL',
    ADD COLUMN notification_status VARCHAR(20) NOT NULL DEFAULT 'NONE',
    ADD COLUMN sent_at DATETIME(6) NULL;
