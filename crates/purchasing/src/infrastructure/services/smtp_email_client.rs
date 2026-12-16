//! Pengiriman email PO lewat SMTP nyata memakai `lettre`.

use crate::ports::notification::EmailClient;
use lettre::{
    AsyncTransport, Message, Tokio1Executor,
    message::{Attachment, Mailbox, MultiPart, SinglePart, header::ContentType},
    transport::smtp::{AsyncSmtpTransport, authentication::Credentials},
};
use shared::{config::SmtpConfig, error::AppError};
use std::str::FromStr;

/// Client email yang mengirim pesan dan lampiran PDF lewat server SMTP.
pub struct SmtpEmailClient {
    from_name: String,
    from_email: String,
    transport: Option<AsyncSmtpTransport<Tokio1Executor>>,
    connection: Option<SmtpConnection>,
}

struct SmtpConnection {
    host: String,
    port: u16,
    username: String,
    password: String,
}

impl SmtpEmailClient {
    /// Buat client dari konfigurasi env. Koneksi SMTP dibuat saat email dikirim.
    pub fn new(config: &SmtpConfig) -> Self {
        Self {
            from_name: config.from_name.clone(),
            from_email: config.from_email.clone(),
            transport: None,
            connection: Some(SmtpConnection {
                host: config.host.clone(),
                port: config.port,
                username: config.username.clone(),
                password: config.password.clone(),
            }),
        }
    }

    /// Buat client dengan transport siap pakai, dipakai test dengan server lokal.
    pub fn from_transport(
        transport: AsyncSmtpTransport<Tokio1Executor>,
        from_name: impl Into<String>,
        from_email: impl Into<String>,
    ) -> Self {
        Self {
            from_name: from_name.into(),
            from_email: from_email.into(),
            transport: Some(transport),
            connection: None,
        }
    }

    fn build_transport(
        connection: &SmtpConnection,
    ) -> Result<AsyncSmtpTransport<Tokio1Executor>, AppError> {
        let builder = if connection.port == 465 {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&connection.host)
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&connection.host)
        }
        .map_err(|err| AppError::Internal(anyhow::anyhow!("gagal menyiapkan SMTP: {err}")))?
        .port(connection.port);

        let builder = if connection.username.is_empty() {
            builder
        } else {
            builder.credentials(Credentials::new(
                connection.username.clone(),
                connection.password.clone(),
            ))
        };
        Ok(builder.build())
    }

    fn build_message(
        &self,
        to: &str,
        subject: &str,
        body: &str,
        attachment: &[u8],
        filename: &str,
    ) -> Result<Message, AppError> {
        let from_address = lettre::Address::from_str(&self.from_email)
            .map_err(|_| AppError::validation("alamat email pengirim SMTP tidak valid"))?;
        let to_address = lettre::Address::from_str(to)
            .map_err(|_| AppError::validation("email supplier tidak valid"))?;
        let from_name = (!self.from_name.trim().is_empty()).then(|| self.from_name.clone());
        let pdf_type = ContentType::parse("application/pdf").map_err(|err| {
            AppError::Internal(anyhow::anyhow!("content type PDF tidak valid: {err}"))
        })?;

        Message::builder()
            .from(Mailbox::new(from_name, from_address))
            .to(Mailbox::new(None, to_address))
            .subject(subject)
            .date_now()
            .multipart(
                MultiPart::mixed()
                    .singlepart(SinglePart::plain(body.to_string()))
                    .singlepart(
                        Attachment::new(filename.to_string()).body(attachment.to_vec(), pdf_type),
                    ),
            )
            .map_err(|err| AppError::Internal(anyhow::anyhow!("gagal menyusun email: {err}")))
    }

    async fn transport(&self) -> Result<AsyncSmtpTransport<Tokio1Executor>, AppError> {
        if let Some(transport) = &self.transport {
            return Ok(transport.clone());
        }
        let connection = self
            .connection
            .as_ref()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("konfigurasi SMTP kosong")))?;
        Self::build_transport(connection)
    }
}

#[async_trait::async_trait]
impl EmailClient for SmtpEmailClient {
    async fn send_email_with_attachment(
        &self,
        to: &str,
        subject: &str,
        body: &str,
        attachment: &[u8],
        filename: &str,
    ) -> Result<(), AppError> {
        let email = self.build_message(to, subject, body, attachment, filename)?;
        let transport = self.transport().await?;
        transport.send(email).await.map_err(|err| {
            AppError::Internal(anyhow::anyhow!("gagal mengirim email SMTP: {err}"))
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
        sync::oneshot,
    };

    struct FakeSmtp {
        port: u16,
        received: oneshot::Receiver<Vec<u8>>,
    }

    async fn start_fake_smtp() -> FakeSmtp {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind server SMTP palsu");
        let port = listener.local_addr().expect("alamat").port();
        let (sender, received) = oneshot::channel();

        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("terima koneksi SMTP");
            let (reader, mut writer) = stream.into_split();
            let mut reader = BufReader::new(reader);
            let mut line = String::new();

            writer
                .write_all(b"220 localhost ESMTP\r\n")
                .await
                .expect("sapaan SMTP");
            let mut data = Vec::new();
            let mut in_data = false;

            loop {
                line.clear();
                let bytes = reader
                    .read_line(&mut line)
                    .await
                    .expect("baca perintah SMTP");
                if bytes == 0 {
                    break;
                }
                if in_data {
                    if line == ".\r\n" {
                        in_data = false;
                        writer.write_all(b"250 OK\r\n").await.expect("balasan DATA");
                    } else {
                        data.extend_from_slice(line.as_bytes());
                    }
                    continue;
                }
                let upper = line.to_ascii_uppercase();
                if upper.starts_with("EHLO") || upper.starts_with("HELO") {
                    writer
                        .write_all(b"250 localhost\r\n")
                        .await
                        .expect("balasan EHLO");
                } else if upper.starts_with("DATA") {
                    in_data = true;
                    writer
                        .write_all(b"354 akhiri dengan titik\r\n")
                        .await
                        .expect("balasan DATA");
                } else if upper.starts_with("QUIT") {
                    writer
                        .write_all(b"221 Bye\r\n")
                        .await
                        .expect("balasan QUIT");
                    break;
                } else {
                    writer
                        .write_all(b"250 OK\r\n")
                        .await
                        .expect("balasan perintah");
                }
            }
            let _ = sender.send(data);
        });

        FakeSmtp { port, received }
    }

    #[tokio::test]
    async fn smtp_mengirim_email_dengan_lampiran_pdf() {
        let server = start_fake_smtp().await;
        let transport = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("127.0.0.1")
            .port(server.port)
            .build();
        let client = SmtpEmailClient::from_transport(transport, "Noto", "no-reply@example.com");
        let pdf = b"%PDF-1.4\nisi pdf\n%%EOF\n";

        client
            .send_email_with_attachment(
                "supplier@example.com",
                "Purchase Order PO-1",
                "Yth. Rekan Supplier",
                pdf,
                "PO-1.pdf",
            )
            .await
            .expect("email terkirim");

        let raw = server.received.await.expect("data email diterima");
        let text = String::from_utf8_lossy(&raw);
        assert!(text.contains("From: Noto <no-reply@example.com>"));
        assert!(text.contains("To: supplier@example.com"));
        assert!(text.contains("Subject: Purchase Order PO-1"));
        assert!(text.contains("Content-Type: multipart/mixed"));
        assert!(text.contains("application/pdf"));
        assert!(text.contains("filename=\"PO-1.pdf\""));
        assert!(text.contains("Yth. Rekan Supplier"));
        assert!(text.contains("%PDF-1.4"), "isi lampiran PDF ada");
    }

    #[tokio::test]
    async fn smtp_menolak_alamat_penerima_tidak_valid() {
        let server = start_fake_smtp().await;
        let transport = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("127.0.0.1")
            .port(server.port)
            .build();
        let client = SmtpEmailClient::from_transport(transport, "Noto", "no-reply@example.com");

        let err = client
            .send_email_with_attachment("bukan-email", "Subjek", "Isi", b"%PDF", "PO.pdf")
            .await
            .expect_err("email tidak valid harus gagal");

        assert!(matches!(err, AppError::Validation(_)));
    }
}
