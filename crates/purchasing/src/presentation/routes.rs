use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use shared::{error::AppError, response::ApiResponse, state::AppState};
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            allocate_purchase_invoices::{
                AllocatePurchaseInvoicesCommand, AllocatePurchaseInvoicesHandler,
            },
            approve_over_receive::{ApproveOverReceiveCommand, ApproveOverReceiveHandler},
            approve_purchase_order::{ApprovePurchaseOrderCommand, ApprovePurchaseOrderHandler},
            create_goods_receipt::{CreateGoodsReceiptCommand, CreateGoodsReceiptHandler},
            create_goods_receipt_item::{
                CreateGoodsReceiptItemCommand, CreateGoodsReceiptItemHandler,
            },
            create_product_supplier::{CreateProductSupplierCommand, CreateProductSupplierHandler},
            create_purchase_invoice::{CreatePurchaseInvoiceCommand, CreatePurchaseInvoiceHandler},
            create_purchase_invoice_item::{
                CreatePurchaseInvoiceItemCommand, CreatePurchaseInvoiceItemHandler,
            },
            create_purchase_order::{CreatePurchaseOrderCommand, CreatePurchaseOrderHandler},
            create_purchase_order_item::{
                CreatePurchaseOrderItemCommand, CreatePurchaseOrderItemHandler,
            },
            create_supplier::{CreateSupplierCommand, CreateSupplierHandler},
            pay_purchase_invoice::{PayPurchaseInvoiceCommand, PayPurchaseInvoiceHandler},
            post_goods_receipt::{PostGoodsReceiptCommand, PostGoodsReceiptHandler},
        },
        queries::{
            ap_aging::{ApAgingHandler, ApAgingQuery},
            get_goods_receipt::{GetGoodsReceiptHandler, GetGoodsReceiptQuery},
            get_goods_receipt_item::{GetGoodsReceiptItemHandler, GetGoodsReceiptItemQuery},
            get_product_supplier::{GetProductSupplierHandler, GetProductSupplierQuery},
            get_purchase_invoice::{GetPurchaseInvoiceHandler, GetPurchaseInvoiceQuery},
            get_purchase_invoice_item::{
                GetPurchaseInvoiceItemHandler, GetPurchaseInvoiceItemQuery,
            },
            get_purchase_order::{GetPurchaseOrderHandler, GetPurchaseOrderQuery},
            get_purchase_order_item::{GetPurchaseOrderItemHandler, GetPurchaseOrderItemQuery},
            get_supplier::{GetSupplierHandler, GetSupplierQuery},
            list_goods_receipt_items::{
                DEFAULT_LIMIT as GRI_DEFAULT_LIMIT, ListGoodsReceiptItemsHandler,
                ListGoodsReceiptItemsQuery,
            },
            list_goods_receipts::{
                DEFAULT_LIMIT as GR_DEFAULT_LIMIT, ListGoodsReceiptsHandler, ListGoodsReceiptsQuery,
            },
            list_product_suppliers::{
                DEFAULT_LIMIT as PS_DEFAULT_LIMIT, ListProductSuppliersHandler,
                ListProductSuppliersQuery,
            },
            list_purchase_invoice_items::{
                DEFAULT_LIMIT as PII_DEFAULT_LIMIT, ListPurchaseInvoiceItemsHandler,
                ListPurchaseInvoiceItemsQuery,
            },
            list_purchase_invoices::{
                DEFAULT_LIMIT as PI_DEFAULT_LIMIT, ListPurchaseInvoicesHandler,
                ListPurchaseInvoicesQuery,
            },
            list_purchase_order_items::{
                DEFAULT_LIMIT as POI_DEFAULT_LIMIT, ListPurchaseOrderItemsHandler,
                ListPurchaseOrderItemsQuery,
            },
            list_purchase_orders::{
                DEFAULT_LIMIT as PO_DEFAULT_LIMIT, ListPurchaseOrdersHandler,
                ListPurchaseOrdersQuery,
            },
            list_suppliers::{DEFAULT_LIMIT, ListSuppliersHandler, ListSuppliersQuery},
        },
    },
    infrastructure::{
        pin_verifier::IdentityPinVerifier,
        repositories::{
            goods_receipt_item_repository::SqlxGoodsReceiptItemRepository,
            goods_receipt_repository::SqlxGoodsReceiptRepository,
            product_supplier_repository::SqlxProductSupplierRepository,
            purchase_invoice_item_repository::SqlxPurchaseInvoiceItemRepository,
            purchase_invoice_repository::SqlxPurchaseInvoiceRepository,
            purchase_order_item_repository::SqlxPurchaseOrderItemRepository,
            purchase_order_repository::SqlxPurchaseOrderRepository,
            supplier_repository::SqlxSupplierRepository,
        },
    },
    presentation::dto::{
        AllocatePurchaseInvoicesRequest, ApAgingBucketResponse, ApAgingResponse,
        ApproveOverReceiveRequest, CreateGoodsReceiptItemRequest, CreateGoodsReceiptRequest,
        CreateProductSupplierRequest, CreatePurchaseInvoiceItemRequest,
        CreatePurchaseInvoiceRequest, CreatePurchaseOrderItemRequest, CreatePurchaseOrderRequest,
        CreateSupplierRequest, GoodsReceiptItemResponse, GoodsReceiptResponse,
        PayPurchaseInvoiceRequest, ProductSupplierResponse, PurchaseInvoiceItemResponse,
        PurchaseInvoiceResponse, PurchaseOrderItemResponse, PurchaseOrderResponse,
        SupplierResponse,
    },
};

/// Router resource purchasing. Digabung ke router privat di `apps/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/purchasing/suppliers",
            get(list_suppliers).post(create_supplier),
        )
        .route("/api/v1/purchasing/suppliers/{id}", get(get_supplier))
        .route(
            "/api/v1/purchasing/product-suppliers",
            get(list_product_suppliers).post(create_product_supplier),
        )
        .route(
            "/api/v1/purchasing/product-suppliers/{id}",
            get(get_product_supplier),
        )
        .route(
            "/api/v1/purchasing/purchase-orders",
            get(list_purchase_orders).post(create_purchase_order),
        )
        .route(
            "/api/v1/purchasing/purchase-orders/{id}",
            get(get_purchase_order),
        )
        .route(
            "/api/v1/purchasing/purchase-orders/{id}/approve",
            post(approve_purchase_order),
        )
        .route(
            "/api/v1/purchasing/purchase-order-items",
            get(list_purchase_order_items).post(create_purchase_order_item),
        )
        .route(
            "/api/v1/purchasing/purchase-order-items/{id}",
            get(get_purchase_order_item),
        )
        .route(
            "/api/v1/purchasing/goods-receipts",
            get(list_goods_receipts).post(create_goods_receipt),
        )
        .route(
            "/api/v1/purchasing/goods-receipts/{id}",
            get(get_goods_receipt),
        )
        .route(
            "/api/v1/purchasing/goods-receipts/{id}/post",
            post(post_goods_receipt),
        )
        .route(
            "/api/v1/purchasing/goods-receipts/{id}/approve-over-receive",
            post(approve_over_receive),
        )
        .route(
            "/api/v1/purchasing/goods-receipt-items",
            get(list_goods_receipt_items).post(create_goods_receipt_item),
        )
        .route(
            "/api/v1/purchasing/goods-receipt-items/{id}",
            get(get_goods_receipt_item),
        )
        .route(
            "/api/v1/purchasing/purchase-invoices",
            get(list_purchase_invoices).post(create_purchase_invoice),
        )
        .route(
            "/api/v1/purchasing/purchase-invoices/{id}",
            get(get_purchase_invoice),
        )
        .route(
            "/api/v1/purchasing/purchase-invoices/aging",
            get(ap_aging_purchase_invoices),
        )
        .route(
            "/api/v1/purchasing/purchase-invoices/allocate",
            post(allocate_purchase_invoices),
        )
        .route(
            "/api/v1/purchasing/purchase-invoices/{id}/pay",
            post(pay_purchase_invoice),
        )
        .route(
            "/api/v1/purchasing/purchase-invoice-items",
            get(list_purchase_invoice_items).post(create_purchase_invoice_item),
        )
        .route(
            "/api/v1/purchasing/purchase-invoice-items/{id}",
            get(get_purchase_invoice_item),
        )
}

/// `POST /api/v1/purchasing/suppliers` → `201` berisi supplier baru.
async fn create_supplier(
    State(state): State<AppState>,
    Json(req): Json<CreateSupplierRequest>,
) -> Result<(StatusCode, Json<ApiResponse<SupplierResponse>>), AppError> {
    let repo = SqlxSupplierRepository::new(state.pool.clone());

    let supplier = CreateSupplierHandler::new(&repo)
        .handle(CreateSupplierCommand {
            code: req.code,
            name: req.name,
            contact_person: req.contact_person,
            email: req.email,
            phone: req.phone,
            address: req.address,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(SupplierResponse::from(&supplier))),
    ))
}

/// `GET /api/v1/purchasing/suppliers` dengan paginasi.
async fn list_suppliers(
    State(state): State<AppState>,
    Query(params): Query<ListSuppliersParams>,
) -> Result<Json<ApiResponse<Vec<SupplierResponse>>>, AppError> {
    let repo = SqlxSupplierRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);

    let suppliers = ListSuppliersHandler::new(&repo)
        .handle(ListSuppliersQuery { limit, offset })
        .await?;
    let data: Vec<SupplierResponse> = suppliers.iter().map(SupplierResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/suppliers/{id}` → `404` bila tidak ada.
async fn get_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<SupplierResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id supplier tidak valid"))?;
    let repo = SqlxSupplierRepository::new(state.pool.clone());

    let supplier = GetSupplierHandler::new(&repo)
        .handle(GetSupplierQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(SupplierResponse::from(&supplier))))
}

/// `POST /api/v1/purchasing/product-suppliers` → `201` berisi hubungan baru.
async fn create_product_supplier(
    State(state): State<AppState>,
    Json(req): Json<CreateProductSupplierRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProductSupplierResponse>>), AppError> {
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    let item = CreateProductSupplierHandler::new(&repo)
        .handle(CreateProductSupplierCommand {
            product_id: req.product_id,
            supplier_id: req.supplier_id,
            lead_time_days: req.lead_time_days,
            min_order_quantity: req.min_order_quantity,
            preferred_price: req.preferred_price,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ProductSupplierResponse::from(&item))),
    ))
}

/// `GET /api/v1/purchasing/product-suppliers` dengan filter produk + paginasi.
async fn list_product_suppliers(
    State(state): State<AppState>,
    Query(params): Query<ListProductSuppliersParams>,
) -> Result<Json<ApiResponse<Vec<ProductSupplierResponse>>>, AppError> {
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    let items = ListProductSuppliersHandler::new(&repo)
        .handle(ListProductSuppliersQuery {
            product_id: params.product_id,
            limit: params.limit.unwrap_or(PS_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<ProductSupplierResponse> =
        items.iter().map(ProductSupplierResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/product-suppliers/{id}` → `404` bila tidak ada.
async fn get_product_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ProductSupplierResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id hubungan produk-supplier tidak valid"))?;
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    let item = GetProductSupplierHandler::new(&repo)
        .handle(GetProductSupplierQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(ProductSupplierResponse::from(&item))))
}

#[derive(Deserialize)]
struct ListSuppliersParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

/// `POST /api/v1/purchasing/purchase-orders` → `201` berisi PO baru (status draft).
async fn create_purchase_order(
    State(state): State<AppState>,
    Json(req): Json<CreatePurchaseOrderRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PurchaseOrderResponse>>), AppError> {
    let repo = SqlxPurchaseOrderRepository::new(state.pool.clone());

    let order = CreatePurchaseOrderHandler::new(&repo)
        .handle(CreatePurchaseOrderCommand {
            supplier_id: req.supplier_id,
            reference_number: req.reference_number,
            total_amount: req.total_amount,
            tax_amount: req.tax_amount.unwrap_or_default(),
            discount_amount: req.discount_amount.unwrap_or_default(),
            notes: req.notes,
            created_by: req.created_by,
            expected_delivery: req.expected_delivery,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PurchaseOrderResponse::from(&order))),
    ))
}

/// `GET /api/v1/purchasing/purchase-orders` dengan paginasi.
async fn list_purchase_orders(
    State(state): State<AppState>,
    Query(params): Query<ListPurchaseOrdersParams>,
) -> Result<Json<ApiResponse<Vec<PurchaseOrderResponse>>>, AppError> {
    let repo = SqlxPurchaseOrderRepository::new(state.pool.clone());

    let orders = ListPurchaseOrdersHandler::new(&repo)
        .handle(ListPurchaseOrdersQuery {
            limit: params.limit.unwrap_or(PO_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<PurchaseOrderResponse> = orders.iter().map(PurchaseOrderResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/purchase-orders/{id}` → `404` bila tidak ada.
async fn get_purchase_order(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PurchaseOrderResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id purchase order tidak valid"))?;
    let repo = SqlxPurchaseOrderRepository::new(state.pool.clone());

    let order = GetPurchaseOrderHandler::new(&repo)
        .handle(GetPurchaseOrderQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PurchaseOrderResponse::from(&order))))
}

/// `POST /api/v1/purchasing/purchase-orders/{id}/approve` → `200` bila PO disetujui.
async fn approve_purchase_order(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PurchaseOrderResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id purchase order tidak valid"))?;
    let repo = SqlxPurchaseOrderRepository::new(state.pool.clone());

    let order = ApprovePurchaseOrderHandler::new(&repo)
        .handle(ApprovePurchaseOrderCommand { id })
        .await?;

    Ok(Json(ApiResponse::ok(PurchaseOrderResponse::from(&order))))
}

/// `POST /api/v1/purchasing/purchase-order-items` → `201` berisi baris baru.
async fn create_purchase_order_item(
    State(state): State<AppState>,
    Json(req): Json<CreatePurchaseOrderItemRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PurchaseOrderItemResponse>>), AppError> {
    let repo = SqlxPurchaseOrderItemRepository::new(state.pool.clone());

    let item = CreatePurchaseOrderItemHandler::new(&repo)
        .handle(CreatePurchaseOrderItemCommand {
            purchase_order_id: req.purchase_order_id,
            product_id: req.product_id,
            quantity: req.quantity,
            unit_price: req.unit_price,
            discount_percent: req.discount_percent.unwrap_or_default(),
            tax_rate: req.tax_rate.unwrap_or_default(),
            total_price: req.total_price,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PurchaseOrderItemResponse::from(&item))),
    ))
}

/// `GET /api/v1/purchasing/purchase-order-items` dengan filter PO + paginasi.
async fn list_purchase_order_items(
    State(state): State<AppState>,
    Query(params): Query<ListPurchaseOrderItemsParams>,
) -> Result<Json<ApiResponse<Vec<PurchaseOrderItemResponse>>>, AppError> {
    let repo = SqlxPurchaseOrderItemRepository::new(state.pool.clone());

    let items = ListPurchaseOrderItemsHandler::new(&repo)
        .handle(ListPurchaseOrderItemsQuery {
            purchase_order_id: params.purchase_order_id,
            limit: params.limit.unwrap_or(POI_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<PurchaseOrderItemResponse> =
        items.iter().map(PurchaseOrderItemResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/purchase-order-items/{id}` → `404` bila tidak ada.
async fn get_purchase_order_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PurchaseOrderItemResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id baris purchase order tidak valid"))?;
    let repo = SqlxPurchaseOrderItemRepository::new(state.pool.clone());

    let item = GetPurchaseOrderItemHandler::new(&repo)
        .handle(GetPurchaseOrderItemQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PurchaseOrderItemResponse::from(
        &item,
    ))))
}

/// `POST /api/v1/purchasing/goods-receipts` → `201` berisi penerimaan baru.
async fn create_goods_receipt(
    State(state): State<AppState>,
    Json(req): Json<CreateGoodsReceiptRequest>,
) -> Result<(StatusCode, Json<ApiResponse<GoodsReceiptResponse>>), AppError> {
    let repo = SqlxGoodsReceiptRepository::new(state.pool.clone());

    let receipt = CreateGoodsReceiptHandler::new(&repo)
        .handle(CreateGoodsReceiptCommand {
            purchase_order_id: req.purchase_order_id,
            reference_number: req.reference_number,
            warehouse_id: req.warehouse_id,
            received_by: req.received_by,
            notes: req.notes,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(GoodsReceiptResponse::from(&receipt))),
    ))
}

/// `GET /api/v1/purchasing/goods-receipts` dengan filter PO + paginasi.
async fn list_goods_receipts(
    State(state): State<AppState>,
    Query(params): Query<ListGoodsReceiptsParams>,
) -> Result<Json<ApiResponse<Vec<GoodsReceiptResponse>>>, AppError> {
    let repo = SqlxGoodsReceiptRepository::new(state.pool.clone());

    let receipts = ListGoodsReceiptsHandler::new(&repo)
        .handle(ListGoodsReceiptsQuery {
            purchase_order_id: params.purchase_order_id,
            limit: params.limit.unwrap_or(GR_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<GoodsReceiptResponse> = receipts.iter().map(GoodsReceiptResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/goods-receipts/{id}` → `404` bila tidak ada.
async fn get_goods_receipt(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<GoodsReceiptResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id penerimaan barang tidak valid"))?;
    let repo = SqlxGoodsReceiptRepository::new(state.pool.clone());

    let receipt = GetGoodsReceiptHandler::new(&repo)
        .handle(GetGoodsReceiptQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(GoodsReceiptResponse::from(&receipt))))
}

/// `POST /api/v1/purchasing/goods-receipts/{id}/post` → `200` bila stok dan jurnal sudah ditulis.
async fn post_goods_receipt(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<GoodsReceiptResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id penerimaan barang tidak valid"))?;
    let receipts = SqlxGoodsReceiptRepository::new(state.pool.clone());
    let items = SqlxGoodsReceiptItemRepository::new(state.pool.clone());

    let receipt = PostGoodsReceiptHandler::new(&receipts, &items)
        .handle(PostGoodsReceiptCommand { id })
        .await?;

    Ok(Json(ApiResponse::ok(GoodsReceiptResponse::from(&receipt))))
}

/// `POST .../approve-over-receive` → `200` bila PIN approver sah.
///
/// Setelah disetujui, baris penerimaan itu boleh melebihi sisa pesanan.
async fn approve_over_receive(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ApproveOverReceiveRequest>,
) -> Result<Json<ApiResponse<GoodsReceiptResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id penerimaan barang tidak valid"))?;
    let receipts = SqlxGoodsReceiptRepository::new(state.pool.clone());
    let pins = IdentityPinVerifier::new(state.pool.clone());

    let receipt = ApproveOverReceiveHandler::new(&receipts, &pins)
        .handle(ApproveOverReceiveCommand {
            receipt_id: id,
            approver_id: req.approver_id,
            pin: req.pin,
        })
        .await?;

    Ok(Json(ApiResponse::ok(GoodsReceiptResponse::from(&receipt))))
}

/// `POST /api/v1/purchasing/goods-receipt-items` → `201` berisi baris baru.
async fn create_goods_receipt_item(
    State(state): State<AppState>,
    Json(req): Json<CreateGoodsReceiptItemRequest>,
) -> Result<(StatusCode, Json<ApiResponse<GoodsReceiptItemResponse>>), AppError> {
    let repo = SqlxGoodsReceiptItemRepository::new(state.pool.clone());

    let item = CreateGoodsReceiptItemHandler::new(&repo)
        .handle(CreateGoodsReceiptItemCommand {
            goods_receipt_id: req.goods_receipt_id,
            purchase_order_item_id: req.purchase_order_item_id,
            product_id: req.product_id,
            quantity: req.quantity,
            rejected_quantity: req.rejected_quantity,
            unit_price: req.unit_price,
            total_price: req.total_price,
            reject_reason: req.reject_reason,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(GoodsReceiptItemResponse::from(&item))),
    ))
}

/// `GET /api/v1/purchasing/goods-receipt-items` dengan filter penerimaan.
async fn list_goods_receipt_items(
    State(state): State<AppState>,
    Query(params): Query<ListGoodsReceiptItemsParams>,
) -> Result<Json<ApiResponse<Vec<GoodsReceiptItemResponse>>>, AppError> {
    let repo = SqlxGoodsReceiptItemRepository::new(state.pool.clone());

    let items = ListGoodsReceiptItemsHandler::new(&repo)
        .handle(ListGoodsReceiptItemsQuery {
            goods_receipt_id: params.goods_receipt_id,
            limit: params.limit.unwrap_or(GRI_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<GoodsReceiptItemResponse> =
        items.iter().map(GoodsReceiptItemResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/goods-receipt-items/{id}` → `404` bila tidak ada.
async fn get_goods_receipt_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<GoodsReceiptItemResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id baris penerimaan barang tidak valid"))?;
    let repo = SqlxGoodsReceiptItemRepository::new(state.pool.clone());

    let item = GetGoodsReceiptItemHandler::new(&repo)
        .handle(GetGoodsReceiptItemQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(GoodsReceiptItemResponse::from(&item))))
}

/// `POST /api/v1/purchasing/purchase-invoices` → `201` berisi tagihan baru.
async fn create_purchase_invoice(
    State(state): State<AppState>,
    Json(req): Json<CreatePurchaseInvoiceRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PurchaseInvoiceResponse>>), AppError> {
    let repo = SqlxPurchaseInvoiceRepository::new(state.pool.clone());

    let invoice = CreatePurchaseInvoiceHandler::new(&repo)
        .handle(CreatePurchaseInvoiceCommand {
            purchase_order_id: req.purchase_order_id,
            supplier_id: req.supplier_id,
            invoice_number: req.invoice_number,
            issue_date: req.issue_date,
            due_date: req.due_date,
            total_amount: req.total_amount,
            tax_amount: req.tax_amount.unwrap_or_default(),
            notes: req.notes,
            created_by: req.created_by,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PurchaseInvoiceResponse::from(&invoice))),
    ))
}

/// `GET /api/v1/purchasing/purchase-invoices` dengan filter PO + paginasi.
async fn list_purchase_invoices(
    State(state): State<AppState>,
    Query(params): Query<ListPurchaseInvoicesParams>,
) -> Result<Json<ApiResponse<Vec<PurchaseInvoiceResponse>>>, AppError> {
    let repo = SqlxPurchaseInvoiceRepository::new(state.pool.clone());

    let invoices = ListPurchaseInvoicesHandler::new(&repo)
        .handle(ListPurchaseInvoicesQuery {
            purchase_order_id: params.purchase_order_id,
            limit: params.limit.unwrap_or(PI_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<PurchaseInvoiceResponse> =
        invoices.iter().map(PurchaseInvoiceResponse::from).collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/purchase-invoices/{id}` → `404` bila tidak ada.
async fn get_purchase_invoice(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PurchaseInvoiceResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id tagihan tidak valid"))?;
    let repo = SqlxPurchaseInvoiceRepository::new(state.pool.clone());

    let invoice = GetPurchaseInvoiceHandler::new(&repo)
        .handle(GetPurchaseInvoiceQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PurchaseInvoiceResponse::from(
        &invoice,
    ))))
}

/// `POST /api/v1/purchasing/purchase-invoices/allocate` → `200` bila alokasi pembayaran berhasil.
async fn allocate_purchase_invoices(
    State(state): State<AppState>,
    Json(req): Json<AllocatePurchaseInvoicesRequest>,
) -> Result<Json<ApiResponse<Vec<PurchaseInvoiceResponse>>>, AppError> {
    let repo = SqlxPurchaseInvoiceRepository::new(state.pool.clone());

    let allocations = req
        .allocations
        .into_iter()
        .map(|allocation| {
            crate::cqrs::commands::allocate_purchase_invoices::PurchaseInvoiceAllocation {
                invoice_id: allocation.invoice_id,
                amount: allocation.amount,
            }
        })
        .collect();

    let invoices = AllocatePurchaseInvoicesHandler::new(&repo)
        .handle(AllocatePurchaseInvoicesCommand { allocations })
        .await?;

    Ok(Json(ApiResponse::ok(
        invoices.iter().map(PurchaseInvoiceResponse::from).collect(),
    )))
}

/// `POST /api/v1/purchasing/purchase-invoices/{id}/pay` → `200` bila jurnal kas sudah ditulis.
async fn pay_purchase_invoice(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<PayPurchaseInvoiceRequest>>,
) -> Result<Json<ApiResponse<PurchaseInvoiceResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id tagihan tidak valid"))?;
    let repo = SqlxPurchaseInvoiceRepository::new(state.pool.clone());

    let amount = body.and_then(|json| json.amount.clone());

    let invoice = PayPurchaseInvoiceHandler::new(&repo)
        .handle(PayPurchaseInvoiceCommand { id, amount })
        .await?;

    Ok(Json(ApiResponse::ok(PurchaseInvoiceResponse::from(
        &invoice,
    ))))
}

/// `GET /api/v1/purchasing/purchase-invoices/aging` → `200` berisi bucket umur hutang.
async fn ap_aging_purchase_invoices(
    State(state): State<AppState>,
    Query(params): Query<ApAgingParams>,
) -> Result<Json<ApiResponse<ApAgingResponse>>, AppError> {
    let as_of = match params.as_of {
        Some(value) => value
            .parse::<jiff::civil::Date>()
            .map_err(|_| AppError::validation("tanggal as_of tidak valid"))?,
        None => jiff::Timestamp::now()
            .in_tz("UTC")
            .expect("UTC valid")
            .date(),
    };

    let repo = SqlxPurchaseInvoiceRepository::new(state.pool.clone());
    let buckets = ApAgingHandler::new(&repo)
        .handle(ApAgingQuery { as_of })
        .await?;

    let data = ApAgingResponse {
        as_of,
        buckets: buckets
            .into_iter()
            .map(|bucket| ApAgingBucketResponse {
                bucket: bucket.bucket,
                total_amount: bucket.total_amount,
            })
            .collect(),
    };

    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct ApAgingParams {
    as_of: Option<String>,
}

/// `POST /api/v1/purchasing/purchase-invoice-items` → `201` berisi baris baru.
async fn create_purchase_invoice_item(
    State(state): State<AppState>,
    Json(req): Json<CreatePurchaseInvoiceItemRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PurchaseInvoiceItemResponse>>), AppError> {
    let repo = SqlxPurchaseInvoiceItemRepository::new(state.pool.clone());

    let item = CreatePurchaseInvoiceItemHandler::new(&repo)
        .handle(CreatePurchaseInvoiceItemCommand {
            purchase_invoice_id: req.purchase_invoice_id,
            product_id: req.product_id,
            quantity: req.quantity,
            unit_price: req.unit_price,
            total_price: req.total_price,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PurchaseInvoiceItemResponse::from(&item))),
    ))
}

/// `GET /api/v1/purchasing/purchase-invoice-items` dengan filter tagihan.
async fn list_purchase_invoice_items(
    State(state): State<AppState>,
    Query(params): Query<ListPurchaseInvoiceItemsParams>,
) -> Result<Json<ApiResponse<Vec<PurchaseInvoiceItemResponse>>>, AppError> {
    let repo = SqlxPurchaseInvoiceItemRepository::new(state.pool.clone());

    let items = ListPurchaseInvoiceItemsHandler::new(&repo)
        .handle(ListPurchaseInvoiceItemsQuery {
            purchase_invoice_id: params.purchase_invoice_id,
            limit: params.limit.unwrap_or(PII_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    let data: Vec<PurchaseInvoiceItemResponse> = items
        .iter()
        .map(PurchaseInvoiceItemResponse::from)
        .collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/purchase-invoice-items/{id}` → `404` bila tidak ada.
async fn get_purchase_invoice_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PurchaseInvoiceItemResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id baris tagihan tidak valid"))?;
    let repo = SqlxPurchaseInvoiceItemRepository::new(state.pool.clone());

    let item = GetPurchaseInvoiceItemHandler::new(&repo)
        .handle(GetPurchaseInvoiceItemQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(PurchaseInvoiceItemResponse::from(
        &item,
    ))))
}

#[derive(Deserialize)]
struct ListPurchaseInvoicesParams {
    purchase_order_id: Option<Uuid>,
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ListPurchaseInvoiceItemsParams {
    purchase_invoice_id: Option<Uuid>,
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ListPurchaseOrdersParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ListPurchaseOrderItemsParams {
    purchase_order_id: Option<Uuid>,
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ListGoodsReceiptsParams {
    purchase_order_id: Option<Uuid>,
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ListGoodsReceiptItemsParams {
    goods_receipt_id: Option<Uuid>,
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize)]
struct ListProductSuppliersParams {
    product_id: Option<Uuid>,
    limit: Option<u32>,
    offset: Option<u32>,
}
