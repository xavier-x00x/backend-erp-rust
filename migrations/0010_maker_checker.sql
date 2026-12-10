-- ============================================================
-- 0010_maker_checker.sql
-- Modul system: nomor urut dokumen dan proposal maker-checker.
-- Jalankan: mysql -u root --skip-password noto < migrations/0010_maker_checker.sql
-- Aman diulang: semua perintah memakai IF NOT EXISTS.
-- ============================================================

SET NAMES utf8mb4;

-- Nomor urut per prefix dan periode (YYMM), mis. PRD/2601/00001.
CREATE TABLE IF NOT EXISTS number_sequences (
    id          BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    prefix      VARCHAR(16) NOT NULL,
    period      CHAR(4) NOT NULL,
    last_number INT NOT NULL DEFAULT 0,
    updated_at  DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                            ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_number_sequences_prefix_period (prefix, period)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- Satu proposal = satu permintaan perubahan master data yang menunggu review.
CREATE TABLE IF NOT EXISTS master_data_proposals (
    id               CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    reference_number VARCHAR(50) NOT NULL,
    entity_type      VARCHAR(30) NOT NULL,
    action_type      VARCHAR(10) NOT NULL,
    total_items      INT NOT NULL DEFAULT 0,
    status           VARCHAR(10) NOT NULL DEFAULT 'PENDING',
    proposed_by_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    reviewed_by_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    reviewed_at      DATETIME(6) NULL,
    reason           TEXT NULL,
    review_notes     TEXT NULL,
    created_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    updated_at       DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)
                                ON UPDATE CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_master_data_proposals_reference (reference_number),
    KEY idx_master_data_proposals_entity_type (entity_type),
    KEY idx_master_data_proposals_status (status),
    KEY idx_master_data_proposals_proposed_by (proposed_by_id),
    CONSTRAINT fk_master_data_proposals_proposed_by
        FOREIGN KEY (proposed_by_id) REFERENCES users (id),
    CONSTRAINT fk_master_data_proposals_reviewed_by
        FOREIGN KEY (reviewed_by_id) REFERENCES users (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- Satu item = satu perubahan data; payload disimpan apa adanya sebagai JSON.
CREATE TABLE IF NOT EXISTS master_data_proposal_items (
    id            CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    proposal_id   CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    seq_no        INT NOT NULL,
    entity_id     CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL,
    action_type   VARCHAR(20) NOT NULL,
    payload_json  LONGTEXT NOT NULL,
    snapshot_json LONGTEXT NULL,
    created_at    DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
    PRIMARY KEY (id),
    UNIQUE KEY uq_master_data_proposal_items_seq (proposal_id, seq_no),
    KEY idx_master_data_proposal_items_entity (entity_id),
    CONSTRAINT fk_master_data_proposal_items_proposal
        FOREIGN KEY (proposal_id) REFERENCES master_data_proposals (id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
