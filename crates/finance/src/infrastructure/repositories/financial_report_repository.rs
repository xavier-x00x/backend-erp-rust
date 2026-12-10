use crate::{
    domain::financial_report::{
        AccountSummaryItem, BalanceSheetReport, BalanceSheetSection, GeneralLedgerLine,
        GeneralLedgerReport, ProfitAndLossReport,
    },
    domain::trial_balance::{TrialBalanceItem, TrialBalanceReport},
    ports::financial_report_repository::FinancialReportRepository,
};
use bigdecimal::{BigDecimal, Zero};
use jiff::civil::Date as CivilDate;
use shared::{error::AppError, time_conv::date_to_sql};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SqlxFinancialReportRepository {
    pool: MySqlPool,
}

impl SqlxFinancialReportRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct AccountRow {
    id: String,
    code: String,
    name: String,
    account_type: String,
}

#[derive(sqlx::FromRow)]
struct SumRow {
    debit: Option<BigDecimal>,
    credit: Option<BigDecimal>,
}

#[async_trait::async_trait]
impl FinancialReportRepository for SqlxFinancialReportRepository {
    async fn trial_balance(
        &self,
        start_date: CivilDate,
        end_date: CivilDate,
    ) -> Result<TrialBalanceReport, AppError> {
        let accounts = sqlx::query_as::<_, AccountRow>(
            "SELECT id, code, name, type AS account_type FROM chart_of_accounts WHERE is_active = true ORDER BY code ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut items = Vec::with_capacity(accounts.len());
        let mut total_debit = BigDecimal::from(0);
        let mut total_credit = BigDecimal::from(0);

        for account in accounts {
            let account_id = Uuid::parse_str(&account.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id akun tidak valid")))?;
            let sum = sqlx::query_as::<_, SumRow>(
                "SELECT COALESCE(SUM(jl.debit), 0) AS debit, COALESCE(SUM(jl.credit), 0) AS credit \
                 FROM journal_entry_lines jl \
                 JOIN journal_entries je ON je.id = jl.journal_entry_id \
                 WHERE je.posted = true AND je.entry_date >= ? AND je.entry_date <= ? AND jl.account_id = ?",
            )
            .bind(date_to_sql(start_date))
            .bind(date_to_sql(end_date))
            .bind(account.id.clone())
            .fetch_one(&self.pool)
            .await?;

            let debit = sum.debit.unwrap_or_else(|| BigDecimal::from(0));
            let credit = sum.credit.unwrap_or_else(|| BigDecimal::from(0));
            total_debit += debit.clone();
            total_credit += credit.clone();

            items.push(TrialBalanceItem {
                account_id,
                code: account.code,
                name: account.name,
                account_type: account.account_type,
                debit,
                credit,
            });
        }

        Ok(TrialBalanceReport {
            start_date,
            end_date,
            items,
            total_debit,
            total_credit,
        })
    }

    async fn general_ledger(
        &self,
        account_id: Uuid,
        start_date: CivilDate,
        end_date: CivilDate,
    ) -> Result<GeneralLedgerReport, AppError> {
        #[derive(sqlx::FromRow)]
        struct AccRow {
            code: String,
            name: String,
            account_type: String,
        }
        let acc = sqlx::query_as::<_, AccRow>(
            "SELECT code, name, type AS account_type FROM chart_of_accounts WHERE id = ?",
        )
        .bind(account_id.to_string())
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::not_found("akun tidak ditemukan"))?;

        let normal_debit = matches!(acc.account_type.as_str(), "ASSET" | "EXPENSE");

        // beginning balance
        let beg: SumRow = sqlx::query_as::<_, SumRow>(
            "SELECT COALESCE(SUM(jl.debit),0) AS debit, COALESCE(SUM(jl.credit),0) AS credit \
             FROM journal_entry_lines jl JOIN journal_entries je ON je.id = jl.journal_entry_id \
             WHERE je.posted = true AND je.entry_date < ? AND jl.account_id = ?",
        )
        .bind(date_to_sql(start_date))
        .bind(account_id.to_string())
        .fetch_one(&self.pool)
        .await?;
        let beg_debit = beg.debit.unwrap_or_else(|| BigDecimal::from(0));
        let beg_credit = beg.credit.unwrap_or_else(|| BigDecimal::from(0));
        let beginning_balance = if normal_debit {
            beg_debit.clone() - beg_credit.clone()
        } else {
            beg_credit.clone() - beg_debit.clone()
        };

        // entries in range
        #[derive(sqlx::FromRow)]
        struct EntryRow {
            entry_date: time::Date,
            reference_number: String,
            description: Option<String>,
            line_description: Option<String>,
            debit: BigDecimal,
            credit: BigDecimal,
            #[sqlx(rename = "line_order")]
            _line_order: i32,
        }
        let rows = sqlx::query_as::<_, EntryRow>(
            "SELECT je.entry_date, je.reference_number, je.description, jl.description AS line_description, jl.debit, jl.credit, jl.line_order \
             FROM journal_entry_lines jl JOIN journal_entries je ON je.id = jl.journal_entry_id \
             WHERE je.posted = true AND je.entry_date >= ? AND je.entry_date <= ? AND jl.account_id = ? \
             ORDER BY je.entry_date ASC, jl.line_order ASC",
        )
        .bind(date_to_sql(start_date))
        .bind(date_to_sql(end_date))
        .bind(account_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let mut entries = Vec::with_capacity(rows.len());
        let mut total_debit = BigDecimal::from(0);
        let mut total_credit = BigDecimal::from(0);
        let mut running = beginning_balance.clone();
        for row in rows {
            let d = row.debit;
            let c = row.credit;
            if normal_debit {
                running = running.clone() + d.clone() - c.clone();
            } else {
                running = running.clone() + c.clone() - d.clone();
            }
            total_debit += d.clone();
            total_credit += c.clone();
            let desc = row
                .line_description
                .filter(|v| !v.trim().is_empty())
                .or(row.description)
                .unwrap_or_default();
            entries.push(GeneralLedgerLine {
                entry_date: shared::time_conv::sql_to_date(row.entry_date).unwrap(),
                reference_number: row.reference_number,
                description: desc,
                debit: d,
                credit: c,
                running_balance: running.clone(),
            });
        }
        let ending_balance = running;

        Ok(GeneralLedgerReport {
            account_id,
            account_code: acc.code,
            account_name: acc.name,
            account_type: acc.account_type,
            start_date,
            end_date,
            beginning_balance,
            total_debit,
            total_credit,
            ending_balance,
            entries,
        })
    }

    async fn profit_and_loss(
        &self,
        start_date: CivilDate,
        end_date: CivilDate,
    ) -> Result<ProfitAndLossReport, AppError> {
        #[derive(sqlx::FromRow)]
        struct AccRow {
            id: String,
            code: String,
            name: String,
            account_type: String,
        }
        let accounts = sqlx::query_as::<_, AccRow>(
            "SELECT id, code, name, type AS account_type FROM chart_of_accounts WHERE is_active = true AND type IN ('REVENUE','EXPENSE') ORDER BY code ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut revenues = Vec::new();
        let mut expenses = Vec::new();
        let mut total_revenue = BigDecimal::from(0);
        let mut total_expense = BigDecimal::from(0);

        for acc in accounts {
            let sum: SumRow = sqlx::query_as::<_, SumRow>(
                "SELECT COALESCE(SUM(jl.debit),0) AS debit, COALESCE(SUM(jl.credit),0) AS credit \
                 FROM journal_entry_lines jl JOIN journal_entries je ON je.id = jl.journal_entry_id \
                 WHERE je.posted = true AND je.entry_date >= ? AND je.entry_date <= ? AND jl.account_id = ?",
            )
            .bind(date_to_sql(start_date))
            .bind(date_to_sql(end_date))
            .bind(acc.id.clone())
            .fetch_one(&self.pool)
            .await?;
            let d = sum.debit.unwrap_or_else(|| BigDecimal::from(0));
            let c = sum.credit.unwrap_or_else(|| BigDecimal::from(0));
            let id = Uuid::parse_str(&acc.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id akun tidak valid")))?;
            if acc.account_type == "REVENUE" {
                let amount = c.clone() - d.clone();
                if !amount.is_zero() {
                    revenues.push(AccountSummaryItem {
                        account_id: id,
                        account_code: acc.code,
                        account_name: acc.name,
                        amount: amount.clone(),
                    });
                }
                total_revenue += amount;
            } else {
                let amount = d.clone() - c.clone();
                if !amount.is_zero() {
                    expenses.push(AccountSummaryItem {
                        account_id: id,
                        account_code: acc.code,
                        account_name: acc.name,
                        amount: amount.clone(),
                    });
                }
                total_expense += amount;
            }
        }

        Ok(ProfitAndLossReport {
            start_date,
            end_date,
            revenues,
            total_revenue: total_revenue.clone(),
            expenses,
            total_expense: total_expense.clone(),
            net_profit: total_revenue - total_expense,
        })
    }

    async fn balance_sheet(&self, as_of_date: CivilDate) -> Result<BalanceSheetReport, AppError> {
        #[derive(sqlx::FromRow)]
        struct AccRow {
            id: String,
            code: String,
            name: String,
            account_type: String,
        }
        let accounts = sqlx::query_as::<_, AccRow>(
            "SELECT id, code, name, type AS account_type FROM chart_of_accounts WHERE is_active = true AND type IN ('ASSET','LIABILITY','EQUITY') ORDER BY code ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut asset_items = Vec::new();
        let mut liability_items = Vec::new();
        let mut equity_items = Vec::new();
        let mut total_assets = BigDecimal::from(0);
        let mut total_liabilities = BigDecimal::from(0);
        let mut total_equity = BigDecimal::from(0);

        for acc in accounts {
            let sum: SumRow = sqlx::query_as::<_, SumRow>(
                "SELECT COALESCE(SUM(jl.debit),0) AS debit, COALESCE(SUM(jl.credit),0) AS credit \
                 FROM journal_entry_lines jl JOIN journal_entries je ON je.id = jl.journal_entry_id \
                 WHERE je.posted = true AND je.entry_date <= ? AND jl.account_id = ?",
            )
            .bind(date_to_sql(as_of_date))
            .bind(acc.id.clone())
            .fetch_one(&self.pool)
            .await?;
            let d = sum.debit.unwrap_or_else(|| BigDecimal::from(0));
            let c = sum.credit.unwrap_or_else(|| BigDecimal::from(0));
            let id = Uuid::parse_str(&acc.id)
                .map_err(|_| AppError::Internal(anyhow::anyhow!("id akun tidak valid")))?;
            if acc.account_type == "ASSET" {
                let amount = d.clone() - c.clone();
                if !amount.is_zero() {
                    asset_items.push(AccountSummaryItem {
                        account_id: id,
                        account_code: acc.code,
                        account_name: acc.name,
                        amount: amount.clone(),
                    });
                }
                total_assets += amount;
            } else if acc.account_type == "LIABILITY" {
                let amount = c.clone() - d.clone();
                if !amount.is_zero() {
                    liability_items.push(AccountSummaryItem {
                        account_id: id,
                        account_code: acc.code,
                        account_name: acc.name,
                        amount: amount.clone(),
                    });
                }
                total_liabilities += amount;
            } else {
                let amount = c.clone() - d.clone();
                if !amount.is_zero() {
                    equity_items.push(AccountSummaryItem {
                        account_id: id,
                        account_code: acc.code,
                        account_name: acc.name,
                        amount: amount.clone(),
                    });
                }
                total_equity += amount;
            }
        }

        // Laba/rugi periode berjalan sampai as_of_date.
        let mut total_revenue = BigDecimal::from(0);
        let mut total_expense = BigDecimal::from(0);
        // Query revenue/expense accounts.
        #[derive(sqlx::FromRow)]
        struct RevExpRow {
            account_type: String,
            debit: Option<BigDecimal>,
            credit: Option<BigDecimal>,
        }
        let revexp = sqlx::query_as::<_, RevExpRow>(
            "SELECT coa.type AS account_type, COALESCE(SUM(jl.debit),0) AS debit, COALESCE(SUM(jl.credit),0) AS credit \
             FROM chart_of_accounts coa \
             LEFT JOIN journal_entry_lines jl ON jl.account_id = coa.id \
             LEFT JOIN journal_entries je ON je.id = jl.journal_entry_id AND je.posted = true AND je.entry_date <= ? \
             WHERE coa.is_active = true AND coa.type IN ('REVENUE','EXPENSE') \
             GROUP BY coa.id, coa.type",
        )
        .bind(date_to_sql(as_of_date))
        .fetch_all(&self.pool)
        .await?;
        for row in revexp {
            let d = row.debit.unwrap_or_else(|| BigDecimal::from(0));
            let c = row.credit.unwrap_or_else(|| BigDecimal::from(0));
            if row.account_type == "REVENUE" {
                total_revenue += c - d;
            } else {
                total_expense += d - c;
            }
        }
        let current_period_net_income = total_revenue - total_expense;
        let equity_accounts_total = total_equity.clone();
        total_equity += current_period_net_income.clone();

        let is_balanced = total_assets == (total_liabilities.clone() + total_equity.clone());

        Ok(BalanceSheetReport {
            as_of_date,
            assets: BalanceSheetSection {
                title: "Aset".to_string(),
                items: asset_items,
                total_amount: total_assets.clone(),
            },
            liabilities: BalanceSheetSection {
                title: "Liabilitas".to_string(),
                items: liability_items,
                total_amount: total_liabilities.clone(),
            },
            equity: BalanceSheetSection {
                title: "Ekuitas".to_string(),
                items: equity_items,
                total_amount: equity_accounts_total.clone(),
            },
            total_assets,
            total_liabilities,
            total_equity,
            current_period_net_income,
            is_balanced,
        })
    }

}
