//! Kontrak notifikasi purchase order ke supplier.

use shared::error::AppError;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait NotificationService: Send + Sync {
    /// Proses notifikasi PO yang berstatus `PENDING`.
    async fn queue_notification(&self, po_id: Uuid) -> Result<(), AppError>;
}

#[async_trait::async_trait]
pub trait WhatsAppClient: Send + Sync {
    async fn send_whatsapp(&self, phone: &str, message: &str) -> Result<(), AppError>;
}

#[async_trait::async_trait]
pub trait EmailClient: Send + Sync {
    async fn send_email_with_attachment(
        &self,
        to: &str,
        subject: &str,
        body: &str,
        attachment: &[u8],
        filename: &str,
    ) -> Result<(), AppError>;
}
