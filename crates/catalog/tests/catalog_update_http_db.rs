//! Test HTTP route PUT update tax, uom, product, dan price_list terhadap MySQL lokal `noto_test`.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use bigdecimal::BigDecimal;
use catalog::presentation::routes::router;
use catalog::{
    domain::category::Category,
    domain::price_list::PriceList,
    domain::product::Product,
    domain::product_composition::ProductComposition,
    domain::product_price::ProductPrice,
    domain::product_uom_conversion::ProductUomConversion,
    domain::tax::Tax,
    domain::uom::Uom,
    infrastructure::repositories::{
        category_repository::SqlxCategoryRepository,
        price_list_repository::SqlxPriceListRepository,
        product_composition_repository::SqlxProductCompositionRepository,
        product_price_repository::SqlxProductPriceRepository,
        product_repository::SqlxProductRepository,
        product_uom_conversion_repository::SqlxProductUomConversionRepository,
        tax_repository::SqlxTaxRepository, uom_repository::SqlxUomRepository,
    },
    ports::{
        category_repository::CategoryRepository, price_list_repository::PriceListRepository,
        product_composition_repository::ProductCompositionRepository,
        product_price_repository::ProductPriceRepository, product_repository::ProductRepository,
        product_uom_conversion_repository::ProductUomConversionRepository,
        tax_repository::TaxRepository, uom_repository::UomRepository,
    },
};
use serde_json::{Value, json};
use serial_test::serial;
use shared::{config::Config, state::AppState};
use sqlx::MySqlPool;
use tower::ServiceExt;

const TEST_DATABASE_URL: &str = "mysql://root@127.0.0.1:3306/noto_test";

async fn test_pool() -> MySqlPool {
    MySqlPool::connect(TEST_DATABASE_URL)
        .await
        .expect("database noto_test harus bisa diakses")
}

async fn reset_all(pool: &MySqlPool) {
    let mut conn = pool.acquire().await.expect("koneksi harus tersedia");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .expect("matikan FK sementara");
    sqlx::query("DELETE FROM product_prices")
        .execute(&mut *conn)
        .await
        .expect("reset product_prices");
    sqlx::query("DELETE FROM product_compositions")
        .execute(&mut *conn)
        .await
        .expect("reset product_compositions");
    sqlx::query("DELETE FROM product_uom_conversions")
        .execute(&mut *conn)
        .await
        .expect("reset product_uom_conversions");
    sqlx::query("DELETE FROM products")
        .execute(&mut *conn)
        .await
        .expect("reset products");
    sqlx::query("DELETE FROM categories")
        .execute(&mut *conn)
        .await
        .expect("reset categories");
    sqlx::query("DELETE FROM price_lists")
        .execute(&mut *conn)
        .await
        .expect("reset price_lists");
    sqlx::query("DELETE FROM taxes")
        .execute(&mut *conn)
        .await
        .expect("reset taxes");
    sqlx::query("DELETE FROM uoms")
        .execute(&mut *conn)
        .await
        .expect("reset uoms");
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .expect("aktifkan FK");
}

fn config() -> Config {
    Config {
        app_port: 0,
        database_url: TEST_DATABASE_URL.to_string(),
        jwt_secret: "rahasia-uji-minimal-32-karakter-ya".to_string(),
        jwt_expiry_seconds: 3600,
    }
}

async fn put(app: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method("PUT")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request valid");
    let res = app.clone().oneshot(req).await.expect("handler berjalan");
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body terbaca");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
#[serial]
async fn put_tax_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let tax = Tax::new(
        "PPN",
        "Pajak Pertambahan Nilai",
        "11.00".parse().expect("desimal valid"),
    )
    .expect("data valid");
    SqlxTaxRepository::new(pool.clone())
        .create(&tax)
        .await
        .expect("seed pajak harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/taxes/{}", tax.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "  PPH  ",
                "name": "  Pajak Penghasilan  ",
                "rate": "5.00",
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxTaxRepository::new(pool.clone())
        .find_by_id(tax.id)
        .await
        .expect("select harus sukses")
        .expect("pajak harus ada");
    assert_eq!(tersimpan.code, "PPH");
    assert_eq!(tersimpan.name, "Pajak Penghasilan");
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_uom_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&uom)
        .await
        .expect("seed satuan harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/uoms/{}", uom.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "  KG  ",
                "name": "  Kilogram  ",
                "abbreviation": "kg",
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxUomRepository::new(pool.clone())
        .find_by_id(uom.id)
        .await
        .expect("select harus sukses")
        .expect("satuan harus ada");
    assert_eq!(tersimpan.code, "KG");
    assert_eq!(tersimpan.name, "Kilogram");
    assert_eq!(tersimpan.abbreviation.as_deref(), Some("kg"));
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_product_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let product = Product::new(
        "SKU-001",
        "Produk A",
        None,
        None,
        None,
        "100".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    SqlxProductRepository::new(pool.clone())
        .create(&product)
        .await
        .expect("seed produk harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/products/{}", product.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "sku": "  SKU-002  ",
                "name": "  Produk B  ",
                "description": "deskripsi",
                "category_id": null,
                "brand_id": null,
                "price": "200",
                "cost_price": "150",
                "stock_quantity": 5,
                "is_tracked": false,
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxProductRepository::new(pool.clone())
        .find_by_id(product.id)
        .await
        .expect("select harus sukses")
        .expect("produk harus ada");
    assert_eq!(tersimpan.sku, "SKU-002");
    assert_eq!(tersimpan.name, "Produk B");
    assert_eq!(tersimpan.stock_quantity, 5);
    assert!(!tersimpan.is_tracked);
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_price_list_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let price_list = PriceList::new("Lama", None, None, None).expect("data valid");
    SqlxPriceListRepository::new(pool.clone())
        .create(&price_list)
        .await
        .expect("seed daftar harga harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/price-lists/{}", price_list.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "  Baru  ",
                "description": "deskripsi",
                "starts_at": "2026-01-01T00:00:00Z",
                "ends_at": "2026-01-02T00:00:00Z",
                "is_active": false
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxPriceListRepository::new(pool.clone())
        .find_by_id(price_list.id)
        .await
        .expect("select harus sukses")
        .expect("daftar harga harus ada");
    assert_eq!(tersimpan.name, "Baru");
    assert_eq!(tersimpan.description.as_deref(), Some("deskripsi"));
    assert!(tersimpan.starts_at.is_some());
    assert!(!tersimpan.is_active);
}

#[tokio::test]
#[serial]
async fn put_tax_id_tidak_valid_mengembalikan_422() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri("/api/v1/catalog/taxes/bukan-uuid")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "code": "PPN",
                "name": "PPN",
                "rate": "0",
                "is_active": true
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
#[serial]
async fn put_product_price_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let price_list = PriceList::new("Harga", None, None, None).expect("data valid");
    SqlxPriceListRepository::new(pool.clone())
        .create(&price_list)
        .await
        .expect("seed price list harus sukses");
    let product = Product::new(
        "SKU",
        "Produk",
        None,
        None,
        None,
        "10".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    SqlxProductRepository::new(pool.clone())
        .create(&product)
        .await
        .expect("seed produk harus sukses");
    let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&uom)
        .await
        .expect("seed uom harus sukses");

    let price = ProductPrice::new(
        price_list.id,
        product.id,
        uom.id,
        "0".parse().expect("desimal valid"),
        "100".parse().expect("desimal valid"),
    )
    .expect("data valid");
    SqlxProductPriceRepository::new(pool.clone())
        .create(&price)
        .await
        .expect("seed harga produk harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let new_uom = Uom::new("KG", "Kilogram", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&new_uom)
        .await
        .expect("seed uom baru harus sukses");

    let request = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/catalog/product-prices/{}", price.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "price_list_id": price_list.id,
                "product_id": product.id,
                "uom_id": new_uom.id,
                "markup_pct": "10",
                "sell_price": "200"
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxProductPriceRepository::new(pool.clone())
        .find_by_id(price.id)
        .await
        .expect("select harus sukses")
        .expect("harga produk harus ada");
    assert_eq!(tersimpan.uom_id, new_uom.id);
    assert_eq!(tersimpan.sell_price.to_string(), "200.00");
}

#[tokio::test]
#[serial]
async fn put_product_composition_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    // seed products via direct insert? Use Product domain + repo
    let product = Product::new(
        "P1",
        "Produk",
        None,
        None,
        None,
        "0".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    let component = Product::new(
        "P2",
        "Komponen",
        None,
        None,
        None,
        "0".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    SqlxProductRepository::new(pool.clone())
        .create(&product)
        .await
        .expect("seed produk harus sukses");
    SqlxProductRepository::new(pool.clone())
        .create(&component)
        .await
        .expect("seed komponen harus sukses");
    let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&uom)
        .await
        .expect("seed uom harus sukses");

    let composition = ProductComposition::new(
        product.id,
        component.id,
        "2".parse().expect("desimal valid"),
        "0".parse().expect("desimal valid"),
        uom.id,
        None,
    )
    .expect("data valid");
    SqlxProductCompositionRepository::new(pool.clone())
        .create(&composition)
        .await
        .expect("seed komposisi harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!(
            "/api/v1/catalog/product-compositions/{}",
            composition.id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "product_id": product.id,
                "component_product_id": component.id,
                "quantity": 5,
                "uom_id": uom.id
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxProductCompositionRepository::new(pool.clone())
        .find_by_id(composition.id)
        .await
        .expect("select harus sukses")
        .expect("komposisi harus ada");
    assert_eq!(tersimpan.quantity, "5".parse::<BigDecimal>().unwrap());
}

#[tokio::test]
#[serial]
async fn put_product_uom_conversion_mengembalikan_200_dan_memperbarui() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let product = Product::new(
        "SKU",
        "Produk",
        None,
        None,
        None,
        "0".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    SqlxProductRepository::new(pool.clone())
        .create(&product)
        .await
        .expect("seed produk harus sukses");
    let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&uom)
        .await
        .expect("seed uom harus sukses");

    let conversion = ProductUomConversion::new(
        product.id,
        uom.id,
        "2.5".parse().expect("desimal valid"),
        Some("BC".into()),
        "10".parse().expect("desimal valid"),
        "5".parse().expect("desimal valid"),
        "2".parse().expect("desimal valid"),
        "1.25".parse().expect("desimal valid"),
        true,
        3,
    )
    .expect("data valid");
    SqlxProductUomConversionRepository::new(pool.clone())
        .create(&conversion)
        .await
        .expect("seed konversi harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri(format!(
            "/api/v1/catalog/product-uom-conversions/{}",
            conversion.id
        ))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "product_id": product.id,
                "uom_id": uom.id,
                "conversion_rate": "3.0",
                "barcode": "BC-2",
                "length": "1",
                "width": "2",
                "height": "3",
                "weight": "0.5",
                "is_stackable": false,
                "max_stack_layer": 1
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::OK);

    let tersimpan = SqlxProductUomConversionRepository::new(pool.clone())
        .find_by_id(conversion.id)
        .await
        .expect("select harus sukses")
        .expect("konversi harus ada");
    assert_eq!(tersimpan.barcode.as_deref(), Some("BC-2"));
    assert!(!tersimpan.is_stackable);
    assert_eq!(tersimpan.max_stack_layer, 1);
}

#[tokio::test]
#[serial]
async fn put_product_composition_id_tidak_valid_mengembalikan_422() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let request = Request::builder()
        .method("PUT")
        .uri("/api/v1/catalog/product-compositions/bukan-uuid")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "product_id": uuid::Uuid::now_v7(),
                "component_product_id": uuid::Uuid::now_v7(),
                "quantity": 1,
                "uom_id": uuid::Uuid::now_v7()
            })
            .to_string(),
        ))
        .expect("request valid");

    let response = app.oneshot(request).await.expect("handler berjalan");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
#[serial]
async fn put_dengan_id_relasi_tidak_ada_mengembalikan_422() {
    let pool = test_pool().await;
    reset_all(&pool).await;

    let category = Category::new("Kategori", None, None, 0).expect("data valid");
    SqlxCategoryRepository::new(pool.clone())
        .create(&category)
        .await
        .expect("seed kategori harus sukses");
    let product = Product::new(
        "SKU-FK",
        "Produk",
        None,
        Some(category.id),
        None,
        "10".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    let component = Product::new(
        "SKU-FK-2",
        "Komponen",
        None,
        None,
        None,
        "10".parse().expect("desimal valid"),
        None,
        0,
        true,
    )
    .expect("data valid");
    let product_repo = SqlxProductRepository::new(pool.clone());
    product_repo
        .create(&product)
        .await
        .expect("seed produk harus sukses");
    product_repo
        .create(&component)
        .await
        .expect("seed komponen harus sukses");
    let uom = Uom::new("PCS", "Pieces", None).expect("data valid");
    SqlxUomRepository::new(pool.clone())
        .create(&uom)
        .await
        .expect("seed uom harus sukses");
    let price_list = PriceList::new("Daftar", None, None, None).expect("data valid");
    SqlxPriceListRepository::new(pool.clone())
        .create(&price_list)
        .await
        .expect("seed daftar harga harus sukses");
    let price = ProductPrice::new(
        price_list.id,
        product.id,
        uom.id,
        "0".parse().expect("desimal valid"),
        "10".parse().expect("desimal valid"),
    )
    .expect("data valid");
    SqlxProductPriceRepository::new(pool.clone())
        .create(&price)
        .await
        .expect("seed harga produk harus sukses");
    let composition = ProductComposition::new(
        product.id,
        component.id,
        "2".parse().expect("desimal valid"),
        "0".parse().expect("desimal valid"),
        uom.id,
        None,
    )
    .expect("data valid");
    SqlxProductCompositionRepository::new(pool.clone())
        .create(&composition)
        .await
        .expect("seed komposisi harus sukses");
    let conversion = ProductUomConversion::new(
        product.id,
        uom.id,
        "2.5".parse().expect("desimal valid"),
        None,
        "0".parse().expect("desimal valid"),
        "0".parse().expect("desimal valid"),
        "0".parse().expect("desimal valid"),
        "0".parse().expect("desimal valid"),
        false,
        0,
    )
    .expect("data valid");
    SqlxProductUomConversionRepository::new(pool.clone())
        .create(&conversion)
        .await
        .expect("seed konversi harus sukses");

    let state = AppState::new(pool.clone(), config());
    let app = router().with_state(state.clone());

    let unknown = uuid::Uuid::now_v7().to_string();
    let cases = [
        (
            format!("/api/v1/catalog/categories/{}", category.id),
            json!({
                "name": "Kategori",
                "description": null,
                "parent_id": unknown,
                "sort_order": 0,
                "is_active": true
            }),
        ),
        (
            format!("/api/v1/catalog/products/{}", product.id),
            json!({
                "sku": "SKU-FK",
                "name": "Produk",
                "description": null,
                "category_id": unknown,
                "brand_id": null,
                "price": "10",
                "cost_price": null,
                "stock_quantity": 0,
                "is_tracked": true,
                "is_active": true
            }),
        ),
        (
            format!("/api/v1/catalog/product-prices/{}", price.id),
            json!({
                "price_list_id": price_list.id,
                "product_id": product.id,
                "uom_id": unknown,
                "markup_pct": "0",
                "sell_price": "10"
            }),
        ),
        (
            format!("/api/v1/catalog/product-compositions/{}", composition.id),
            json!({
                "product_id": product.id,
                "component_product_id": component.id,
                "quantity": 2,
                "uom_id": unknown
            }),
        ),
        (
            format!("/api/v1/catalog/product-uom-conversions/{}", conversion.id),
            json!({
                "product_id": product.id,
                "uom_id": unknown,
                "conversion_rate": "2.5",
                "barcode": null,
                "length": "0",
                "width": "0",
                "height": "0",
                "weight": "0",
                "is_stackable": false,
                "max_stack_layer": 0
            }),
        ),
    ];

    for (uri, body) in cases {
        let (status, response) = put(&app, &uri, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "uri: {uri}");
        assert_eq!(
            response["errors"][0]["code"], "ERR_VALIDATION",
            "uri: {uri}"
        );
    }
}
