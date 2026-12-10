use crate::domain::chart_of_account::ChartOfAccount;
use crate::ports::chart_of_account_repository::ChartOfAccountRepository;
use shared::error::AppError;
use uuid::Uuid;

pub struct UpdateChartOfAccountCommand {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub parent_id: Option<Uuid>,
    pub is_active: bool,
}
pub struct UpdateChartOfAccountHandler<'a> {
    repo: &'a dyn ChartOfAccountRepository,
}
impl<'a> UpdateChartOfAccountHandler<'a> {
    pub fn new(repo: &'a dyn ChartOfAccountRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(
        &self,
        cmd: UpdateChartOfAccountCommand,
    ) -> Result<ChartOfAccount, AppError> {
        let mut item = self
            .repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| AppError::not_found("chart of account tidak ditemukan"))?;

        // Cegah siklus pada parent.
        if let Some(mut parent_id) = cmd.parent_id {
            let mut visited = std::collections::HashSet::new();
            while visited.insert(parent_id) {
                if parent_id == cmd.id {
                    return Err(AppError::validation(
                        "chart of account induk membentuk siklus",
                    ));
                }
                match self.repo.find_by_id(parent_id).await? {
                    Some(parent) => match parent.parent_id {
                        Some(next) => parent_id = next,
                        None => break,
                    },
                    None => break,
                }
            }
        }

        item.update(
            cmd.code,
            cmd.name,
            cmd.account_type,
            cmd.parent_id,
            cmd.is_active,
        )
        .map_err(|e| AppError::validation(e.to_string()))?;

        self.repo.update(&item).await?;
        Ok(item)
    }
}
