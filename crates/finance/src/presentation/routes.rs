use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::Deserialize;
use shared::{error::AppError, response::ApiResponse, state::AppState};
use uuid::Uuid;

use crate::{
    cqrs::{
        commands::{
            create_account_mapping::{CreateAccountMappingCommand, CreateAccountMappingHandler},
            create_chart_of_account::{CreateChartOfAccountCommand, CreateChartOfAccountHandler},
            create_financial_report_snapshot::{
                CreateFinancialReportSnapshotCommand, CreateFinancialReportSnapshotHandler,
            },
            create_journal_entry::{CreateJournalEntryCommand, CreateJournalEntryHandler},
            create_journal_entry_line::{
                CreateJournalEntryLineCommand, CreateJournalEntryLineHandler,
            },
            create_payment_method::{CreatePaymentMethodCommand, CreatePaymentMethodHandler},
            deactivate_chart_of_account::{
                DeactivateChartOfAccountCommand, DeactivateChartOfAccountHandler,
            },
            deactivate_payment_method::{
                DeactivatePaymentMethodCommand, DeactivatePaymentMethodHandler,
            },
            update_chart_of_account::{UpdateChartOfAccountCommand, UpdateChartOfAccountHandler},
            update_payment_method::{UpdatePaymentMethodCommand, UpdatePaymentMethodHandler},
        },
        queries::{
            get_account_mapping::{GetAccountMappingHandler, GetAccountMappingQuery},
            get_balance_sheet::{GetBalanceSheetHandler, GetBalanceSheetQuery},
            get_chart_of_account::{GetChartOfAccountHandler, GetChartOfAccountQuery},
            get_financial_report_snapshot::{
                GetFinancialReportSnapshotHandler, GetFinancialReportSnapshotQuery,
            },
            get_general_ledger::{GetGeneralLedgerHandler, GetGeneralLedgerQuery},
            get_journal_entry::{GetJournalEntryHandler, GetJournalEntryQuery},
            get_journal_entry_line::{GetJournalEntryLineHandler, GetJournalEntryLineQuery},
            get_payment_method::{GetPaymentMethodHandler, GetPaymentMethodQuery},
            get_profit_and_loss::{GetProfitAndLossHandler, GetProfitAndLossQuery},
            get_trial_balance::{GetTrialBalanceHandler, GetTrialBalanceQuery},
            list_account_mappings::{
                DEFAULT_LIMIT as AM_DEFAULT_LIMIT, ListAccountMappingsHandler,
                ListAccountMappingsQuery,
            },
            list_chart_of_accounts::{
                DEFAULT_LIMIT as COA_DEFAULT_LIMIT, ListChartOfAccountsHandler,
                ListChartOfAccountsQuery,
            },
            list_financial_report_snapshots::{
                DEFAULT_LIMIT as FRS_DEFAULT_LIMIT, ListFinancialReportSnapshotsHandler,
                ListFinancialReportSnapshotsQuery,
            },
            list_journal_entries::{
                DEFAULT_LIMIT as JE_DEFAULT_LIMIT, ListJournalEntriesHandler,
                ListJournalEntriesQuery,
            },
            list_journal_entry_lines::{
                DEFAULT_LIMIT as JEL_DEFAULT_LIMIT, ListJournalEntryLinesHandler,
                ListJournalEntryLinesQuery,
            },
            list_payment_methods::{
                DEFAULT_LIMIT as PM_DEFAULT_LIMIT, ListPaymentMethodsHandler,
                ListPaymentMethodsQuery,
            },
        },
    },
    infrastructure::repositories::{
        SqlxAccountMappingRepository, SqlxChartOfAccountRepository, SqlxFinancialReportRepository,
        SqlxFinancialReportSnapshotRepository, SqlxJournalEntryLineRepository,
        SqlxJournalEntryRepository, SqlxPaymentMethodRepository,
    },
    presentation::dto::{
        AccountMappingResponse, BalanceSheetResponse, ChartOfAccountResponse,
        CreateAccountMappingRequest, CreateChartOfAccountRequest,
        CreateFinancialReportSnapshotRequest, CreateJournalEntryLineRequest,
        CreateJournalEntryRequest, CreatePaymentMethodRequest, FinancialReportSnapshotResponse,
        GeneralLedgerResponse, JournalEntryLineResponse, JournalEntryResponse,
        PaymentMethodResponse, ProfitAndLossResponse, TrialBalanceResponse,
        UpdateChartOfAccountRequest, UpdatePaymentMethodRequest,
    },
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/finance/chart-of-accounts",
            get(list_chart_of_accounts).post(create_chart_of_account),
        )
        .route(
            "/api/v1/finance/chart-of-accounts/{id}",
            get(get_chart_of_account)
                .put(update_chart_of_account)
                .delete(deactivate_chart_of_account),
        )
        .route(
            "/api/v1/finance/payment-methods",
            get(list_payment_methods).post(create_payment_method),
        )
        .route(
            "/api/v1/finance/payment-methods/{id}",
            get(get_payment_method)
                .put(update_payment_method)
                .delete(deactivate_payment_method),
        )
        .route(
            "/api/v1/finance/account-mappings",
            get(list_account_mappings).post(create_account_mapping),
        )
        .route(
            "/api/v1/finance/account-mappings/{id}",
            get(get_account_mapping),
        )
        .route(
            "/api/v1/finance/journal-entries",
            get(list_journal_entries).post(create_journal_entry),
        )
        .route(
            "/api/v1/finance/journal-entries/{id}",
            get(get_journal_entry),
        )
        .route(
            "/api/v1/finance/journal-entry-lines",
            get(list_journal_entry_lines).post(create_journal_entry_line),
        )
        .route(
            "/api/v1/finance/journal-entry-lines/{id}",
            get(get_journal_entry_line),
        )
        .route(
            "/api/v1/finance/financial-report-snapshots",
            get(list_financial_report_snapshots).post(create_financial_report_snapshot),
        )
        .route(
            "/api/v1/finance/financial-report-snapshots/{id}",
            get(get_financial_report_snapshot),
        )
        .route(
            "/api/v1/finance/reports/trial-balance",
            get(get_trial_balance),
        )
        .route(
            "/api/v1/finance/reports/general-ledger",
            get(get_general_ledger),
        )
        .route(
            "/api/v1/finance/reports/profit-and-loss",
            get(get_profit_and_loss),
        )
        .route(
            "/api/v1/finance/reports/balance-sheet",
            get(get_balance_sheet),
        )
}

async fn create_chart_of_account(
    State(state): State<AppState>,
    Json(req): Json<CreateChartOfAccountRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ChartOfAccountResponse>>), AppError> {
    let repo = SqlxChartOfAccountRepository::new(state.pool.clone());
    let item = CreateChartOfAccountHandler::new(&repo)
        .handle(CreateChartOfAccountCommand {
            code: req.code,
            name: req.name,
            account_type: req.account_type,
            parent_id: req.parent_id,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(ChartOfAccountResponse::from(&item))),
    ))
}

async fn get_chart_of_account(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ChartOfAccountResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id chart of account tidak valid"))?;
    let repo = SqlxChartOfAccountRepository::new(state.pool.clone());
    let item = GetChartOfAccountHandler::new(&repo)
        .handle(GetChartOfAccountQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(ChartOfAccountResponse::from(&item))))
}

async fn update_chart_of_account(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateChartOfAccountRequest>,
) -> Result<Json<ApiResponse<ChartOfAccountResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id chart of account tidak valid"))?;
    let repo = SqlxChartOfAccountRepository::new(state.pool.clone());
    let item = UpdateChartOfAccountHandler::new(&repo)
        .handle(UpdateChartOfAccountCommand {
            id,
            code: req.code,
            name: req.name,
            account_type: req.account_type,
            parent_id: req.parent_id,
            is_active: req.is_active,
        })
        .await?;
    Ok(Json(ApiResponse::ok(ChartOfAccountResponse::from(&item))))
}

async fn deactivate_chart_of_account(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id chart of account tidak valid"))?;
    let repo = SqlxChartOfAccountRepository::new(state.pool.clone());
    DeactivateChartOfAccountHandler::new(&repo)
        .handle(DeactivateChartOfAccountCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_chart_of_accounts(
    State(state): State<AppState>,
    Query(params): Query<ListChartOfAccountsParams>,
) -> Result<Json<ApiResponse<Vec<ChartOfAccountResponse>>>, AppError> {
    let repo = SqlxChartOfAccountRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(COA_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListChartOfAccountsHandler::new(&repo)
        .handle(ListChartOfAccountsQuery { limit, offset })
        .await?;
    let data: Vec<ChartOfAccountResponse> =
        items.iter().map(ChartOfAccountResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct ListChartOfAccountsParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_payment_method(
    State(state): State<AppState>,
    Json(req): Json<CreatePaymentMethodRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PaymentMethodResponse>>), AppError> {
    let repo = SqlxPaymentMethodRepository::new(state.pool.clone());
    let item = CreatePaymentMethodHandler::new(&repo)
        .handle(CreatePaymentMethodCommand {
            code: req.code,
            name: req.name,
            description: req.description,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(PaymentMethodResponse::from(&item))),
    ))
}

async fn get_payment_method(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<PaymentMethodResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id payment method tidak valid"))?;
    let repo = SqlxPaymentMethodRepository::new(state.pool.clone());
    let item = GetPaymentMethodHandler::new(&repo)
        .handle(GetPaymentMethodQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(PaymentMethodResponse::from(&item))))
}

async fn update_payment_method(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePaymentMethodRequest>,
) -> Result<Json<ApiResponse<PaymentMethodResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id payment method tidak valid"))?;
    let repo = SqlxPaymentMethodRepository::new(state.pool.clone());
    let item = UpdatePaymentMethodHandler::new(&repo)
        .handle(UpdatePaymentMethodCommand {
            id,
            code: req.code,
            name: req.name,
            description: req.description,
            is_active: req.is_active,
        })
        .await?;
    Ok(Json(ApiResponse::ok(PaymentMethodResponse::from(&item))))
}

async fn deactivate_payment_method(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id payment method tidak valid"))?;
    let repo = SqlxPaymentMethodRepository::new(state.pool.clone());
    DeactivatePaymentMethodHandler::new(&repo)
        .handle(DeactivatePaymentMethodCommand { id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_payment_methods(
    State(state): State<AppState>,
    Query(params): Query<ListPaymentMethodsParams>,
) -> Result<Json<ApiResponse<Vec<PaymentMethodResponse>>>, AppError> {
    let repo = SqlxPaymentMethodRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(PM_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListPaymentMethodsHandler::new(&repo)
        .handle(ListPaymentMethodsQuery { limit, offset })
        .await?;
    let data: Vec<PaymentMethodResponse> = items.iter().map(PaymentMethodResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct ListPaymentMethodsParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_account_mapping(
    State(state): State<AppState>,
    Json(req): Json<CreateAccountMappingRequest>,
) -> Result<(StatusCode, Json<ApiResponse<AccountMappingResponse>>), AppError> {
    let repo = SqlxAccountMappingRepository::new(state.pool.clone());
    let item = CreateAccountMappingHandler::new(&repo)
        .handle(CreateAccountMappingCommand {
            from_account_id: req.from_account_id,
            to_account_id: req.to_account_id,
            description: req.description,
            store_id: req.store_id,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(AccountMappingResponse::from(&item))),
    ))
}

async fn get_account_mapping(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<AccountMappingResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id account mapping tidak valid"))?;
    let repo = SqlxAccountMappingRepository::new(state.pool.clone());
    let item = GetAccountMappingHandler::new(&repo)
        .handle(GetAccountMappingQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(AccountMappingResponse::from(&item))))
}

async fn list_account_mappings(
    State(state): State<AppState>,
    Query(params): Query<ListAccountMappingsParams>,
) -> Result<Json<ApiResponse<Vec<AccountMappingResponse>>>, AppError> {
    let repo = SqlxAccountMappingRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(AM_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListAccountMappingsHandler::new(&repo)
        .handle(ListAccountMappingsQuery { limit, offset })
        .await?;
    let data: Vec<AccountMappingResponse> =
        items.iter().map(AccountMappingResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct ListAccountMappingsParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_journal_entry(
    State(state): State<AppState>,
    Json(req): Json<CreateJournalEntryRequest>,
) -> Result<(StatusCode, Json<ApiResponse<JournalEntryResponse>>), AppError> {
    let repo = SqlxJournalEntryRepository::new(state.pool.clone());
    let item = CreateJournalEntryHandler::new(&repo)
        .handle(CreateJournalEntryCommand {
            reference_number: req.reference_number,
            description: req.description,
            entry_date: req.entry_date,
            notes: req.notes,
            created_by: req.created_by,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(JournalEntryResponse::from(&item))),
    ))
}

async fn get_journal_entry(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<JournalEntryResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id journal entry tidak valid"))?;
    let repo = SqlxJournalEntryRepository::new(state.pool.clone());
    let item = GetJournalEntryHandler::new(&repo)
        .handle(GetJournalEntryQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(JournalEntryResponse::from(&item))))
}

async fn list_journal_entries(
    State(state): State<AppState>,
    Query(params): Query<ListJournalEntriesParams>,
) -> Result<Json<ApiResponse<Vec<JournalEntryResponse>>>, AppError> {
    let repo = SqlxJournalEntryRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(JE_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListJournalEntriesHandler::new(&repo)
        .handle(ListJournalEntriesQuery { limit, offset })
        .await?;
    let data: Vec<JournalEntryResponse> = items.iter().map(JournalEntryResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct ListJournalEntriesParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_journal_entry_line(
    State(state): State<AppState>,
    Json(req): Json<CreateJournalEntryLineRequest>,
) -> Result<(StatusCode, Json<ApiResponse<JournalEntryLineResponse>>), AppError> {
    let repo = SqlxJournalEntryLineRepository::new(state.pool.clone());
    let item = CreateJournalEntryLineHandler::new(&repo)
        .handle(CreateJournalEntryLineCommand {
            journal_entry_id: req.journal_entry_id,
            account_id: req.account_id,
            debit: req.debit,
            credit: req.credit,
            description: req.description,
            line_order: req.line_order.unwrap_or(0),
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(JournalEntryLineResponse::from(&item))),
    ))
}

async fn get_journal_entry_line(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<JournalEntryLineResponse>>, AppError> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::validation("id baris jurnal tidak valid"))?;
    let repo = SqlxJournalEntryLineRepository::new(state.pool.clone());
    let item = GetJournalEntryLineHandler::new(&repo)
        .handle(GetJournalEntryLineQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(JournalEntryLineResponse::from(&item))))
}

async fn list_journal_entry_lines(
    State(state): State<AppState>,
    Query(params): Query<ListJournalEntryLinesParams>,
) -> Result<Json<ApiResponse<Vec<JournalEntryLineResponse>>>, AppError> {
    let repo = SqlxJournalEntryLineRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(JEL_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListJournalEntryLinesHandler::new(&repo)
        .handle(ListJournalEntryLinesQuery { limit, offset })
        .await?;
    let data: Vec<JournalEntryLineResponse> =
        items.iter().map(JournalEntryLineResponse::from).collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct ListJournalEntryLinesParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn create_financial_report_snapshot(
    State(state): State<AppState>,
    Json(req): Json<CreateFinancialReportSnapshotRequest>,
) -> Result<
    (
        StatusCode,
        Json<ApiResponse<FinancialReportSnapshotResponse>>,
    ),
    AppError,
> {
    let repo = SqlxFinancialReportSnapshotRepository::new(state.pool.clone());
    let item = CreateFinancialReportSnapshotHandler::new(&repo)
        .handle(CreateFinancialReportSnapshotCommand {
            report_type: req.report_type,
            period_start: req.period_start,
            period_end: req.period_end,
            generated_by: req.generated_by,
            data: req.data,
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::ok(FinancialReportSnapshotResponse::from(
            &item,
        ))),
    ))
}

async fn get_financial_report_snapshot(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<FinancialReportSnapshotResponse>>, AppError> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::validation("id snapshot laporan tidak valid"))?;
    let repo = SqlxFinancialReportSnapshotRepository::new(state.pool.clone());
    let item = GetFinancialReportSnapshotHandler::new(&repo)
        .handle(GetFinancialReportSnapshotQuery { id })
        .await?;
    Ok(Json(ApiResponse::ok(
        FinancialReportSnapshotResponse::from(&item),
    )))
}

async fn list_financial_report_snapshots(
    State(state): State<AppState>,
    Query(params): Query<ListFinancialReportSnapshotsParams>,
) -> Result<Json<ApiResponse<Vec<FinancialReportSnapshotResponse>>>, AppError> {
    let repo = SqlxFinancialReportSnapshotRepository::new(state.pool.clone());
    let limit = params.limit.unwrap_or(FRS_DEFAULT_LIMIT);
    let offset = params.offset.unwrap_or(0);
    let items = ListFinancialReportSnapshotsHandler::new(&repo)
        .handle(ListFinancialReportSnapshotsQuery { limit, offset })
        .await?;
    let data: Vec<FinancialReportSnapshotResponse> = items
        .iter()
        .map(FinancialReportSnapshotResponse::from)
        .collect();
    Ok(Json(ApiResponse::ok(data)))
}

#[derive(Deserialize)]
struct ListFinancialReportSnapshotsParams {
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(serde::Deserialize)]
struct TrialBalanceParams {
    start_date: Option<String>,
    end_date: Option<String>,
}

async fn get_trial_balance(
    State(state): State<AppState>,
    Query(params): Query<TrialBalanceParams>,
) -> Result<Json<ApiResponse<TrialBalanceResponse>>, AppError> {
    let start_date = parse_date(params.start_date.as_deref())?;
    let end_date = parse_date(params.end_date.as_deref())?;

    let repo = SqlxFinancialReportRepository::new(state.pool.clone());
    let report = GetTrialBalanceHandler::new(&repo)
        .handle(GetTrialBalanceQuery {
            start_date,
            end_date,
        })
        .await?;

    Ok(Json(ApiResponse::ok(TrialBalanceResponse::from(&report))))
}

#[derive(serde::Deserialize)]
struct GeneralLedgerParams {
    account_id: String,
    start_date: Option<String>,
    end_date: Option<String>,
}

async fn get_general_ledger(
    State(state): State<AppState>,
    Query(params): Query<GeneralLedgerParams>,
) -> Result<Json<ApiResponse<GeneralLedgerResponse>>, AppError> {
    let account_id = uuid::Uuid::parse_str(&params.account_id)
        .map_err(|_| AppError::validation("account_id tidak valid"))?;
    let start_date = parse_date(params.start_date.as_deref())?;
    let end_date = parse_date(params.end_date.as_deref())?;

    let repo = SqlxFinancialReportRepository::new(state.pool.clone());
    let report = GetGeneralLedgerHandler::new(&repo)
        .handle(GetGeneralLedgerQuery {
            account_id,
            start_date,
            end_date,
        })
        .await?;
    Ok(Json(ApiResponse::ok(GeneralLedgerResponse::from(&report))))
}

#[derive(serde::Deserialize)]
struct ReportDateRangeParams {
    start_date: Option<String>,
    end_date: Option<String>,
}

async fn get_profit_and_loss(
    State(state): State<AppState>,
    Query(params): Query<ReportDateRangeParams>,
) -> Result<Json<ApiResponse<ProfitAndLossResponse>>, AppError> {
    let start_date = parse_date(params.start_date.as_deref())?;
    let end_date = parse_date(params.end_date.as_deref())?;

    let repo = SqlxFinancialReportRepository::new(state.pool.clone());
    let report = GetProfitAndLossHandler::new(&repo)
        .handle(GetProfitAndLossQuery {
            start_date,
            end_date,
        })
        .await?;
    Ok(Json(ApiResponse::ok(ProfitAndLossResponse::from(&report))))
}

#[derive(serde::Deserialize)]
struct BalanceSheetParams {
    as_of_date: Option<String>,
}

async fn get_balance_sheet(
    State(state): State<AppState>,
    Query(params): Query<BalanceSheetParams>,
) -> Result<Json<ApiResponse<BalanceSheetResponse>>, AppError> {
    let as_of_date = parse_date(params.as_of_date.as_deref())?;

    let repo = SqlxFinancialReportRepository::new(state.pool.clone());
    let report = GetBalanceSheetHandler::new(&repo)
        .handle(GetBalanceSheetQuery { as_of_date })
        .await?;
    Ok(Json(ApiResponse::ok(BalanceSheetResponse::from(&report))))
}

fn parse_date(value: Option<&str>) -> Result<jiff::civil::Date, AppError> {
    match value {
        Some(v) => v
            .parse::<jiff::civil::Date>()
            .map_err(|_| AppError::validation("tanggal tidak valid")),
        None => Ok(jiff::Timestamp::now().in_tz("UTC").expect("UTC").date()),
    }
}
