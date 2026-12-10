-- Seed permission modul purchasing (kode = permission string yang dipakai Go)
-- agar Go dapat memeriksa izin pada database yang sama dengan Rust.
INSERT IGNORE INTO permissions (id, name, code, description)
SELECT UUID(), p.code, p.code, p.code
FROM (
  SELECT 'goods_receipts.cancel' AS code UNION ALL
  SELECT 'goods_receipts.confirm' UNION ALL
  SELECT 'goods_receipts.create' UNION ALL
  SELECT 'goods_receipts.read' UNION ALL
  SELECT 'purchasing.pi.create' UNION ALL
  SELECT 'purchasing.pi.post' UNION ALL
  SELECT 'purchasing.pi.view' UNION ALL
  SELECT 'purchasing.plans.approve' UNION ALL
  SELECT 'purchasing.plans.create' UNION ALL
  SELECT 'purchasing.plans.edit' UNION ALL
  SELECT 'purchasing.plans.read' UNION ALL
  SELECT 'purchasing.plans.realize' UNION ALL
  SELECT 'purchasing.po.approve' UNION ALL
  SELECT 'purchasing.po.cancel' UNION ALL
  SELECT 'purchasing.po.create' UNION ALL
  SELECT 'purchasing.po.delete' UNION ALL
  SELECT 'purchasing.po.submit' UNION ALL
  SELECT 'purchasing.po.update' UNION ALL
  SELECT 'purchasing.po.view' UNION ALL
  SELECT 'purchasing.pp.create' UNION ALL
  SELECT 'purchasing.pp.post' UNION ALL
  SELECT 'purchasing.pp.view' UNION ALL
  SELECT 'purchasing.pr.create' UNION ALL
  SELECT 'purchasing.pr.post' UNION ALL
  SELECT 'purchasing.pr.view' UNION ALL
  SELECT 'purchasing.product_suppliers.view' UNION ALL
  SELECT 'purchasing.reports.read' UNION ALL
  SELECT 'purchasing.supplier_categories.create' UNION ALL
  SELECT 'purchasing.supplier_categories.delete' UNION ALL
  SELECT 'purchasing.supplier_categories.update' UNION ALL
  SELECT 'purchasing.supplier_categories.view' UNION ALL
  SELECT 'purchasing.suppliers.view'
) AS p;

-- Berikan semua permission purchasing ke role admin.
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT '00000000-0000-4000-8000-000000000001', p.id
FROM permissions p
WHERE p.code LIKE 'goods_receipts.%' OR p.code LIKE 'purchasing.%';
