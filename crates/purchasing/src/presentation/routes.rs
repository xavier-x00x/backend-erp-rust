use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::Response,
    routing::{get, post},
};
use serde::Deserialize;
use shared::{
    error::AppError, middleware::AuthUser, permission::PermissionChecker, response::ApiResponse,
    state::AppState,
};
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            allocate_purchase_invoices::{
                AllocatePurchaseInvoicesCommand, AllocatePurchaseInvoicesHandler,
            },
            approve_over_receive::{ApproveOverReceiveCommand, ApproveOverReceiveHandler},
            approve_purchase_order::{ApprovePurchaseOrderCommand, ApprovePurchaseOrderHandler},
            approve_purchase_order_planning::{ApprovePlanningCommand, ApprovePlanningHandler},
            calculate_purchase_order_planning::{
                CalculatePlanningCommand, CalculatePlanningHandler,
            },
            create_direct_goods_receipt::{
                CreateDirectGoodsReceiptCommand, CreateDirectGoodsReceiptHandler,
                DirectGoodsReceiptItem,
            },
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
            create_purchase_return::{
                CreatePurchaseReturnCommand, CreatePurchaseReturnHandler, CreatePurchaseReturnItem,
            },
            create_supplier::{CreateSupplierCommand, CreateSupplierHandler},
            create_supplier_category::{
                CreateSupplierCategoryCommand, CreateSupplierCategoryHandler,
            },
            deactivate_product_supplier::{
                DeactivateProductSupplierCommand, DeactivateProductSupplierHandler,
            },
            deactivate_supplier::{DeactivateSupplierCommand, DeactivateSupplierHandler},
            deactivate_supplier_category::{
                DeactivateSupplierCategoryCommand, DeactivateSupplierCategoryHandler,
            },
            ignore_purchase_order_planning::{IgnorePlanningCommand, IgnorePlanningHandler},
            pay_purchase_invoice::{PayPurchaseInvoiceCommand, PayPurchaseInvoiceHandler},
            post_goods_receipt::{PostGoodsReceiptCommand, PostGoodsReceiptHandler},
            post_purchase_return::{PostPurchaseReturnCommand, PostPurchaseReturnHandler},
            update_product_supplier::{UpdateProductSupplierCommand, UpdateProductSupplierHandler},
            update_purchase_order_planning::{UpdatePlanningCommand, UpdatePlanningHandler},
            update_supplier::{UpdateSupplierCommand, UpdateSupplierHandler},
            update_supplier_category::{
                UpdateSupplierCategoryCommand, UpdateSupplierCategoryHandler,
            },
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
            get_purchase_order_planning::{GetPlanningHandler, GetPlanningQuery},
            get_purchase_return::{GetPurchaseReturnHandler, GetPurchaseReturnQuery},
            get_supplier::{GetSupplierHandler, GetSupplierQuery},
            get_supplier_category::{GetSupplierCategoryHandler, GetSupplierCategoryQuery},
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
            list_purchase_order_plannings::{
                DEFAULT_LIMIT as PLN_DEFAULT_LIMIT, ListPlanningsHandler, ListPlanningsQuery,
            },
            list_purchase_orders::{
                DEFAULT_LIMIT as PO_DEFAULT_LIMIT, ListPurchaseOrdersHandler,
                ListPurchaseOrdersQuery,
            },
            list_purchase_returns::{
                DEFAULT_LIMIT as PRT_DEFAULT_LIMIT, ListPurchaseReturnsHandler,
                ListPurchaseReturnsQuery,
            },
            list_supplier_categories::{
                DEFAULT_LIMIT as SC_DEFAULT_LIMIT, ListSupplierCategoriesHandler,
                ListSupplierCategoriesQuery,
            },
            list_suppliers::{DEFAULT_LIMIT, ListSuppliersHandler, ListSuppliersQuery},
            purchasing_reports::{
                ProductPurchaseAnalysisHandler, PurchasingSummaryHandler, ReportRange,
                UnfulfilledOrdersHandler,
            },
        },
    },
    domain::{
        purchase_order_planning::PurchaseOrderPlanning,
        purchase_return::PurchaseReturn,
        purchasing_report::{ProductPurchaseAnalysis, PurchasingSummary, UnfulfilledOrders},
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
            purchase_order_planning_repository::SqlxPurchaseOrderPlanningRepository,
            purchase_order_repository::SqlxPurchaseOrderRepository,
            purchase_return_repository::SqlxPurchaseReturnRepository,
            purchasing_report_repository::SqlxPurchasingReportRepository,
            supplier_category_repository::SqlxSupplierCategoryRepository,
            supplier_repository::SqlxSupplierRepository,
        },
    },
    presentation::dto::{
        AllocatePurchaseInvoicesRequest, ApAgingBucketResponse, ApAgingResponse,
        ApproveOverReceiveRequest, ApprovePlanningRequest, CalculatePlanningRequest,
        CreateDirectGoodsReceiptRequest, CreateGoodsReceiptItemRequest, CreateGoodsReceiptRequest,
        CreateProductSupplierRequest, CreatePurchaseInvoiceItemRequest,
        CreatePurchaseInvoiceRequest, CreatePurchaseOrderItemRequest, CreatePurchaseOrderRequest,
        CreatePurchaseReturnRequest, CreateSupplierCategoryRequest, CreateSupplierRequest,
        GoodsReceiptItemResponse, GoodsReceiptResponse, PayPurchaseInvoiceRequest,
        ProductSupplierResponse, PurchaseInvoiceItemResponse, PurchaseInvoiceResponse,
        PurchaseOrderItemResponse, PurchaseOrderResponse, SupplierCategoryResponse,
        SupplierResponse, UpdatePlanningRequest, UpdateProductSupplierRequest,
        UpdateSupplierCategoryRequest, UpdateSupplierRequest,
    },
};

/// Router resource purchasing. Digabung ke router privat di `apps/api`.
pub fn router(state: &AppState) -> Router<AppState> {
    let router = Router::new()
        .route(
            "/api/v1/purchasing/suppliers",
            get(list_suppliers).post(create_supplier),
        )
        .route(
            "/api/v1/purchasing/suppliers/{id}",
            get(get_supplier)
                .put(update_supplier)
                .delete(deactivate_supplier),
        )
        .route(
            "/api/v1/purchasing/supplier-categories",
            get(list_supplier_categories).post(create_supplier_category),
        )
        .route(
            "/api/v1/purchasing/supplier-categories/{id}",
            get(get_supplier_category)
                .put(update_supplier_category)
                .delete(deactivate_supplier_category),
        )
        .route(
            "/api/v1/purchasing/product-suppliers",
            get(list_product_suppliers).post(create_product_supplier),
        )
        .route(
            "/api/v1/purchasing/product-suppliers/{id}",
            get(get_product_supplier)
                .put(update_product_supplier)
                .delete(deactivate_product_supplier),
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
        .route(
            "/api/v1/purchasing/goods-receipts/direct",
            post(create_direct_goods_receipt),
        )
        .route(
            "/api/v1/purchasing/purchase-returns",
            get(list_purchase_returns).post(create_purchase_return),
        )
        .route(
            "/api/v1/purchasing/purchase-returns/{id}",
            get(get_purchase_return),
        )
        .route(
            "/api/v1/purchasing/purchase-returns/{id}/post",
            post(post_purchase_return),
        )
        .route(
            "/api/v1/purchasing/purchase-order-plannings",
            get(list_purchase_order_plannings),
        )
        .route(
            "/api/v1/purchasing/purchase-order-plannings/calculate",
            post(calculate_purchase_order_plannings),
        )
        .route(
            "/api/v1/purchasing/purchase-order-plannings/{id}",
            get(get_purchase_order_planning).put(update_purchase_order_planning),
        )
        .route(
            "/api/v1/purchasing/purchase-order-plannings/{id}/approve",
            post(approve_purchase_order_planning),
        )
        .route(
            "/api/v1/purchasing/purchase-order-plannings/{id}/ignore",
            post(ignore_purchase_order_planning),
        )
        .route(
            "/api/v1/purchasing/reports/summary",
            get(purchasing_report_summary),
        )
        .route(
            "/api/v1/purchasing/reports/product-analysis",
            get(purchasing_report_product_analysis),
        )
        .route(
            "/api/v1/purchasing/reports/unfulfilled-orders",
            get(purchasing_report_unfulfilled_orders),
        );

    router.route_layer(axum::middleware::from_fn_with_state(
        std::sync::Arc::clone(&state.permissions),
        purchasing_permission,
    ))
}

/// Kode permission Go per aksi endpoint purchasing.
fn purchasing_permission_code(method: &Method, path: &str) -> Option<&'static str> {
    if path.starts_with("/api/v1/purchasing/supplier-categories") {
        Some("purchasing.supplier_categories.view")
    } else if path.starts_with("/api/v1/purchasing/suppliers") {
        Some("purchasing.suppliers.view")
    } else if path.starts_with("/api/v1/purchasing/product-suppliers") {
        Some("purchasing.product_suppliers.view")
    } else if path == "/api/v1/purchasing/goods-receipts/direct" {
        Some("goods_receipts.create")
    } else if path.starts_with("/api/v1/purchasing/goods-receipts") {
        if method == Method::POST {
            if path.ends_with("/post") || path.ends_with("/approve-over-receive") {
                Some("goods_receipts.confirm")
            } else {
                Some("goods_receipts.create")
            }
        } else {
            Some("goods_receipts.read")
        }
    } else if path.starts_with("/api/v1/purchasing/goods-receipt-items") {
        if method == Method::POST {
            Some("goods_receipts.create")
        } else {
            Some("goods_receipts.read")
        }
    } else if path.starts_with("/api/v1/purchasing/purchase-orders") {
        if method == Method::POST {
            if path.ends_with("/approve") {
                Some("purchasing.po.approve")
            } else {
                Some("purchasing.po.create")
            }
        } else {
            Some("purchasing.po.view")
        }
    } else if path.starts_with("/api/v1/purchasing/purchase-order-items") {
        if method == Method::POST {
            Some("purchasing.po.create")
        } else {
            Some("purchasing.po.view")
        }
    } else if path.starts_with("/api/v1/purchasing/purchase-invoices") {
        if path.ends_with("/aging") {
            Some("purchasing.reports.read")
        } else if path.ends_with("/allocate") {
            Some("purchasing.pi.create")
        } else if path.ends_with("/pay") {
            Some("purchasing.pp.create")
        } else if method == Method::POST {
            Some("purchasing.pi.create")
        } else {
            Some("purchasing.pi.view")
        }
    } else if path.starts_with("/api/v1/purchasing/purchase-invoice-items") {
        if method == Method::POST {
            Some("purchasing.pi.create")
        } else {
            Some("purchasing.pi.view")
        }
    } else if path.starts_with("/api/v1/purchasing/purchase-returns") {
        if path.ends_with("/post") {
            Some("purchasing.pr.post")
        } else if method == Method::POST {
            Some("purchasing.pr.create")
        } else {
            Some("purchasing.pr.view")
        }
    } else if path.starts_with("/api/v1/purchasing/purchase-order-plannings") {
        if path.ends_with("/calculate") {
            Some("purchasing.plans.create")
        } else if path.ends_with("/approve") || path.ends_with("/ignore") {
            Some("purchasing.plans.approve")
        } else if method == Method::PUT {
            Some("purchasing.plans.edit")
        } else if method == Method::POST {
            Some("purchasing.plans.create")
        } else {
            Some("purchasing.plans.read")
        }
    } else if path.starts_with("/api/v1/purchasing/reports") {
        Some("purchasing.reports.read")
    } else {
        None
    }
}

async fn purchasing_permission(
    State(checker): State<std::sync::Arc<PermissionChecker>>,
    req: axum::extract::Request,
    next: Next,
) -> Result<Response, AppError> {
    let user = req
        .extensions()
        .get::<AuthUser>()
        .cloned()
        .ok_or_else(|| AppError::unauthorized("belum login"))?;

    let Some(code) = purchasing_permission_code(req.method(), req.uri().path()) else {
        return Err(AppError::forbidden(
            "permission tidak didefinisikan untuk endpoint ini",
        ));
    };
    if !checker.has(&user.role, code).await? {
        return Err(AppError::forbidden(format!("butuh permission {}", code)));
    }

    Ok(next.run(req).await)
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

/// `PUT /api/v1/purchasing/suppliers/{id}` → `200` berisi supplier terbaru.
async fn update_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateSupplierRequest>,
) -> Result<Json<ApiResponse<SupplierResponse>>, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id supplier tidak valid"))?;
    let repo = SqlxSupplierRepository::new(state.pool.clone());

    let supplier = UpdateSupplierHandler::new(&repo)
        .handle(UpdateSupplierCommand {
            id,
            code: req.code,
            name: req.name,
            contact_person: req.contact_person,
            email: req.email,
            phone: req.phone,
            address: req.address,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(SupplierResponse::from(&supplier))))
}

/// `POST /api/v1/purchasing/supplier-categories` → `201` berisi kategori baru.
async fn create_supplier_category(
    State(state): State<AppState>,
    Json(req): Json<CreateSupplierCategoryRequest>,
) -> Result<(StatusCode, Json<ApiResponse<SupplierCategoryResponse>>), AppError> {
    let repo = SqlxSupplierCategoryRepository::new(state.pool.clone());

    let category = CreateSupplierCategoryHandler::new(&repo)
        .handle(CreateSupplierCategoryCommand {
            name: req.name,
            description: req.description,
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(SupplierCategoryResponse::from(&category))),
    ))
}

/// `GET /api/v1/purchasing/supplier-categories` dengan paginasi.
async fn list_supplier_categories(
    State(state): State<AppState>,
    Query(params): Query<ListSupplierCategoriesParams>,
) -> Result<Json<ApiResponse<Vec<SupplierCategoryResponse>>>, AppError> {
    let repo = SqlxSupplierCategoryRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(SC_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);

    let categories = ListSupplierCategoriesHandler::new(&repo)
        .handle(ListSupplierCategoriesQuery { limit, offset })
        .await?;
    let data: Vec<SupplierCategoryResponse> = categories
        .iter()
        .map(SupplierCategoryResponse::from)
        .collect();

    Ok(Json(ApiResponse::ok(data)))
}

/// `GET /api/v1/purchasing/supplier-categories/{id}` → `404` bila tidak ada.
async fn get_supplier_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<SupplierCategoryResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id kategori supplier tidak valid"))?;
    let repo = SqlxSupplierCategoryRepository::new(state.pool.clone());

    let category = GetSupplierCategoryHandler::new(&repo)
        .handle(GetSupplierCategoryQuery { id })
        .await?;

    Ok(Json(ApiResponse::ok(SupplierCategoryResponse::from(
        &category,
    ))))
}

/// `PUT /api/v1/purchasing/supplier-categories/{id}` → `200` berisi data terbaru.
async fn update_supplier_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateSupplierCategoryRequest>,
) -> Result<Json<ApiResponse<SupplierCategoryResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id kategori supplier tidak valid"))?;
    let repo = SqlxSupplierCategoryRepository::new(state.pool.clone());

    let category = UpdateSupplierCategoryHandler::new(&repo)
        .handle(UpdateSupplierCategoryCommand {
            id,
            name: req.name,
            description: req.description,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(SupplierCategoryResponse::from(
        &category,
    ))))
}

/// `DELETE /api/v1/purchasing/supplier-categories/{id}` → `204` (dinonaktifkan).
async fn deactivate_supplier_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id kategori supplier tidak valid"))?;
    let repo = SqlxSupplierCategoryRepository::new(state.pool.clone());

    DeactivateSupplierCategoryHandler::new(&repo)
        .handle(DeactivateSupplierCategoryCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/v1/purchasing/suppliers/{id}` → `204` (supplier dinonaktifkan).
async fn deactivate_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::validation("id supplier tidak valid"))?;
    let repo = SqlxSupplierRepository::new(state.pool.clone());

    DeactivateSupplierHandler::new(&repo)
        .handle(DeactivateSupplierCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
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

/// `PUT /api/v1/purchasing/product-suppliers/{id}` → `200` berisi data terbaru.
///
/// Ubah sebagian: field yang tidak dikirim memakai nilai lama.
async fn update_product_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateProductSupplierRequest>,
) -> Result<Json<ApiResponse<ProductSupplierResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id hubungan produk-supplier tidak valid"))?;
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    let item = UpdateProductSupplierHandler::new(&repo)
        .handle(UpdateProductSupplierCommand {
            id,
            product_id: req.product_id,
            supplier_id: req.supplier_id,
            lead_time_days: req.lead_time_days,
            min_order_quantity: req.min_order_quantity,
            preferred_price: req.preferred_price,
            is_active: req.is_active,
        })
        .await?;

    Ok(Json(ApiResponse::ok(ProductSupplierResponse::from(&item))))
}

/// `DELETE /api/v1/purchasing/product-suppliers/{id}` → `204` (dinonaktifkan).
async fn deactivate_product_supplier(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id hubungan produk-supplier tidak valid"))?;
    let repo = SqlxProductSupplierRepository::new(state.pool.clone());

    DeactivateProductSupplierHandler::new(&repo)
        .handle(DeactivateProductSupplierCommand { id })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ListSupplierCategoriesParams {
    limit: Option<u32>,
    offset: Option<u32>,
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
            warehouse_id: req.warehouse_id,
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
    let pdf_generator = system::infrastructure::JasperPdfGenerator::new();
    let whatsapp_client = crate::infrastructure::services::LogWhatsAppClient;
    let log_email_client = crate::infrastructure::services::LogEmailClient;
    let smtp_email_client = state
        .config
        .smtp
        .as_ref()
        .map(crate::infrastructure::services::SmtpEmailClient::new);
    let email_client: &dyn crate::ports::notification::EmailClient = match &smtp_email_client {
        Some(client) => client,
        None => &log_email_client,
    };
    let notification_service =
        crate::infrastructure::services::PurchaseOrderNotificationService::new(
            &repo,
            &pdf_generator,
            &whatsapp_client,
            email_client,
        );

    let order = ApprovePurchaseOrderHandler::new(&repo, Some(&notification_service))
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

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    let receipt = PostGoodsReceiptHandler::new(&receipts, &items)
        .handle(&mut uow, PostGoodsReceiptCommand { id })
        .await?;
    uow.commit().await?;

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

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    let invoices = AllocatePurchaseInvoicesHandler::new(&repo)
        .handle(&mut uow, AllocatePurchaseInvoicesCommand { allocations })
        .await?;
    uow.commit().await?;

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

    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    let invoice = PayPurchaseInvoiceHandler::new(&repo)
        .handle(&mut uow, PayPurchaseInvoiceCommand { id, amount })
        .await?;
    uow.commit().await?;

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

#[derive(Deserialize)]
struct ReportParams {
    start_date: jiff::civil::Date,
    end_date: jiff::civil::Date,
    supplier_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct ListPlanningsParams {
    store_id: Option<Uuid>,
    status: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_direct_goods_receipt(
    State(state): State<AppState>,
    Json(req): Json<CreateDirectGoodsReceiptRequest>,
) -> Result<(StatusCode, Json<ApiResponse<GoodsReceiptResponse>>), AppError> {
    let repo = SqlxGoodsReceiptRepository::new(state.pool.clone());
    let cmd = CreateDirectGoodsReceiptCommand {
        supplier_id: req.supplier_id,
        warehouse_id: req.warehouse_id,
        reference_number: req.reference_number,
        received_by: req.received_by,
        notes: req.notes,
        items: req
            .items
            .into_iter()
            .map(|item| DirectGoodsReceiptItem {
                product_id: item.product_id,
                quantity: item.quantity,
                unit_price: item.unit_price,
            })
            .collect(),
    };
    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    let receipt = CreateDirectGoodsReceiptHandler::new(&repo)
        .handle(&mut uow, cmd)
        .await?;
    uow.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(GoodsReceiptResponse::from(&receipt))),
    ))
}

async fn list_purchase_returns(
    State(state): State<AppState>,
    Query(params): Query<ListPurchaseReturnsQueryParams>,
) -> Result<Json<ApiResponse<Vec<PurchaseReturn>>>, AppError> {
    let repo = SqlxPurchaseReturnRepository::new(state.pool.clone());
    let items = ListPurchaseReturnsHandler::new(&repo)
        .handle(ListPurchaseReturnsQuery {
            limit: params.limit.unwrap_or(PRT_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    Ok(Json(ApiResponse::ok(items)))
}

#[derive(Deserialize)]
struct ListPurchaseReturnsQueryParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_purchase_return(
    State(state): State<AppState>,
    Json(req): Json<CreatePurchaseReturnRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PurchaseReturn>>), AppError> {
    let returns = SqlxPurchaseReturnRepository::new(state.pool.clone());
    let invoices = SqlxPurchaseInvoiceRepository::new(state.pool.clone());
    let cmd = CreatePurchaseReturnCommand {
        purchase_invoice_id: req.purchase_invoice_id,
        warehouse_id: req.warehouse_id,
        return_date: req.return_date,
        notes: req.notes,
        created_by: req.created_by,
        items: req
            .items
            .into_iter()
            .map(|item| CreatePurchaseReturnItem {
                product_id: item.product_id,
                quantity: item.quantity,
                unit_price: item.unit_price,
            })
            .collect(),
    };
    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    let ret = CreatePurchaseReturnHandler::new(&returns, &invoices)
        .handle(&mut uow, cmd)
        .await?;
    uow.commit().await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::ok(ret))))
}

async fn get_purchase_return(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<
    Json<ApiResponse<crate::cqrs::queries::get_purchase_return::PurchaseReturnDetail>>,
    AppError,
> {
    let repo = SqlxPurchaseReturnRepository::new(state.pool.clone());
    let detail = GetPurchaseReturnHandler::new(&repo)
        .handle(GetPurchaseReturnQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(detail)))
}

async fn post_purchase_return(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<PurchaseReturn>>, AppError> {
    let repo = SqlxPurchaseReturnRepository::new(state.pool.clone());
    let mut uow = shared::uow::UnitOfWork::begin(&state.pool).await?;
    let ret = PostPurchaseReturnHandler::new(&repo)
        .handle(&mut uow, PostPurchaseReturnCommand { id, user_id: None })
        .await?;
    uow.commit().await?;
    Ok(Json(ApiResponse::ok(ret)))
}

async fn list_purchase_order_plannings(
    State(state): State<AppState>,
    Query(params): Query<ListPlanningsParams>,
) -> Result<Json<ApiResponse<Vec<PurchaseOrderPlanning>>>, AppError> {
    let repo = SqlxPurchaseOrderPlanningRepository::new(state.pool.clone());
    let items = ListPlanningsHandler::new(&repo)
        .handle(ListPlanningsQuery {
            store_id: params.store_id,
            status: params.status,
            limit: params.limit.unwrap_or(PLN_DEFAULT_LIMIT),
            offset: params.offset.unwrap_or(0),
        })
        .await?;
    Ok(Json(ApiResponse::ok(items)))
}

async fn get_purchase_order_planning(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<PurchaseOrderPlanning>>, AppError> {
    let repo = SqlxPurchaseOrderPlanningRepository::new(state.pool.clone());
    let p = GetPlanningHandler::new(&repo)
        .handle(GetPlanningQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(p)))
}

async fn calculate_purchase_order_plannings(
    State(state): State<AppState>,
    Json(req): Json<CalculatePlanningRequest>,
) -> Result<Json<ApiResponse<Vec<PurchaseOrderPlanning>>>, AppError> {
    let repo = SqlxPurchaseOrderPlanningRepository::new(state.pool.clone());
    let items = CalculatePlanningHandler::new(&repo, state.pool.clone())
        .handle(CalculatePlanningCommand {
            store_id: req.store_id,
            date: req.date,
        })
        .await?;
    Ok(Json(ApiResponse::ok(items)))
}

async fn update_purchase_order_planning(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePlanningRequest>,
) -> Result<Json<ApiResponse<PurchaseOrderPlanning>>, AppError> {
    let repo = SqlxPurchaseOrderPlanningRepository::new(state.pool.clone());
    let p = UpdatePlanningHandler::new(&repo)
        .handle(UpdatePlanningCommand {
            id,
            order_qty: req.order_qty,
        })
        .await?;
    Ok(Json(ApiResponse::ok(p)))
}

async fn approve_purchase_order_planning(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ApprovePlanningRequest>,
) -> Result<Json<ApiResponse<PurchaseOrderPlanning>>, AppError> {
    let plannings = SqlxPurchaseOrderPlanningRepository::new(state.pool.clone());
    let orders = SqlxPurchaseOrderRepository::new(state.pool.clone());
    let order_items = SqlxPurchaseOrderItemRepository::new(state.pool.clone());
    let product_suppliers = SqlxProductSupplierRepository::new(state.pool.clone());
    let p = ApprovePlanningHandler::new(&plannings, &orders, &order_items, &product_suppliers)
        .handle(ApprovePlanningCommand {
            id,
            order_qty: req.order_qty,
            user_id: req.user_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(p)))
}

async fn ignore_purchase_order_planning(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<PurchaseOrderPlanning>>, AppError> {
    let repo = SqlxPurchaseOrderPlanningRepository::new(state.pool.clone());
    let p = IgnorePlanningHandler::new(&repo)
        .handle(IgnorePlanningCommand { id, user_id: None })
        .await?;
    Ok(Json(ApiResponse::ok(p)))
}

async fn purchasing_report_summary(
    State(state): State<AppState>,
    Query(params): Query<ReportParams>,
) -> Result<Json<ApiResponse<PurchasingSummary>>, AppError> {
    let repo = SqlxPurchasingReportRepository::new(state.pool.clone());
    let report = PurchasingSummaryHandler::new(&repo)
        .handle(ReportRange {
            start_date: params.start_date,
            end_date: params.end_date,
            supplier_id: params.supplier_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}

async fn purchasing_report_product_analysis(
    State(state): State<AppState>,
    Query(params): Query<ReportParams>,
) -> Result<Json<ApiResponse<ProductPurchaseAnalysis>>, AppError> {
    let repo = SqlxPurchasingReportRepository::new(state.pool.clone());
    let report = ProductPurchaseAnalysisHandler::new(&repo)
        .handle(ReportRange {
            start_date: params.start_date,
            end_date: params.end_date,
            supplier_id: params.supplier_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}

async fn purchasing_report_unfulfilled_orders(
    State(state): State<AppState>,
    Query(params): Query<ReportParams>,
) -> Result<Json<ApiResponse<UnfulfilledOrders>>, AppError> {
    let repo = SqlxPurchasingReportRepository::new(state.pool.clone());
    let report = UnfulfilledOrdersHandler::new(&repo)
        .handle(ReportRange {
            start_date: params.start_date,
            end_date: params.end_date,
            supplier_id: params.supplier_id,
        })
        .await?;
    Ok(Json(ApiResponse::ok(report)))
}
