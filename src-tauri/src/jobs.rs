use crate::{
    desktop::{self, Desktop},
    excel::{Book, Employee},
    printer::Printer,
    slip::Period,
};
use lettre::{
    message::{Attachment, Mailbox, MultiPart, SinglePart},
    transport::smtp::authentication::Credentials,
    Message, SmtpTransport, Transport,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CredentialsInput {
    email: String,
    mat_khau_ung_dung: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mail {
    tai_khoan_gmail: CredentialsInput,
    tieu_de: String,
    noi_dung: String,
}

impl Mail {
    fn transport(&self) -> Result<SmtpTransport, String> {
        let account = &self.tai_khoan_gmail;
        if account.email.trim().is_empty() || account.mat_khau_ung_dung.trim().is_empty() {
            return Err("Thiếu tài khoản Gmail hoặc mật khẩu ứng dụng.".into());
        }
        let credentials = Credentials::new(
            account.email.trim().into(),
            account.mat_khau_ung_dung.replace(' ', ""),
        );
        Ok(SmtpTransport::relay("smtp.gmail.com")
            .map_err(|e| e.to_string())?
            .credentials(credentials)
            .timeout(Some(Duration::from_secs(60)))
            .build())
    }
    fn message(&self, nv: &Employee, period: &Period, pdf: Vec<u8>) -> Result<Message, String> {
        let to: lettre::Address = nv
            .email
            .parse()
            .map_err(|_| "Địa chỉ email không hợp lệ.")?;
        let subject = if self.tieu_de.trim().is_empty() {
            "Phiếu lương tháng {{thangNam}}"
        } else {
            &self.tieu_de
        };
        let html = nv.message(period, &self.noi_dung, true);
        let attachment = Attachment::new(nv.filename()).body(
            pdf,
            "application/pdf".parse().map_err(|_| "Lỗi định dạng PDF")?,
        );
        Message::builder()
            .from(
                self.tai_khoan_gmail
                    .email
                    .parse()
                    .map_err(|_| "Gmail người gửi không hợp lệ.")?,
            )
            .to(Mailbox::new(None, to))
            .subject(
                nv.message(period, subject, false)
                    .replace(['\r', '\n'], " "),
            )
            .multipart(
                MultiPart::mixed()
                    .singlepart(SinglePart::html(html))
                    .singlepart(attachment),
            )
            .map_err(|e| e.to_string())
    }
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Action {
    Export,
    Preview,
    Email,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    action: Action,
    revision: u64,
    indexes: Vec<usize>,
    period: Period,
    mail: Option<Mail>,
}

#[derive(Default)]
pub struct JobLock(Mutex<()>);

#[tauri::command]
pub async fn run_job(app: AppHandle, job: Job) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || execute(&app, job))
        .await
        .map_err(|e| e.to_string())?
}

fn execute(app: &AppHandle, job: Job) -> Result<Value, String> {
    let lock = app.state::<JobLock>();
    let _guard = lock
        .0
        .try_lock()
        .map_err(|_| "Đang xử lý phiếu khác, vui lòng đợi.")?;
    let rows = app
        .state::<Mutex<Book>>()
        .lock()
        .map_err(|e| e.to_string())?
        .snapshot(job.revision, &job.indexes)?;
    let (folder, logo) = {
        let state = app.state::<Mutex<Desktop>>();
        let desktop = state.lock().map_err(|e| e.to_string())?;
        (desktop.folder.clone(), desktop.logo_src())
    };
    if job.action == Action::Export && folder.is_none() {
        return Err("Hãy chọn thư mục lưu PDF.".into());
    }
    let mail = if job.action == Action::Email {
        let m = job.mail.as_ref().ok_or("Thiếu cấu hình Gmail.")?;
        Some((m, m.transport()?))
    } else {
        None
    };
    let mut printer: Option<Printer> = None;
    let mut successes = Vec::new();
    let mut failures = Vec::new();
    let total = job.indexes.len();
    let mut filenames = HashSet::new();
    for (pos, &index) in job.indexes.iter().enumerate() {
        let nv = &rows[index];
        let mut process = || -> Result<Value, String> {
            if mail.is_some() && nv.email.parse::<lettre::Address>().is_err() {
                return Err("Thiếu email hoặc địa chỉ email không hợp lệ.".into());
            }
            if job.action == Action::Export && !filenames.insert(nv.filename().to_lowercase()) {
                return Err("Trùng tên tệp với phiếu trước trong cùng đợt xuất.".into());
            }
            if printer.is_none() {
                printer = Some(Printer::new(app)?)
            }
            let html = nv.html(&job.period, &logo);
            let pdf = match printer.as_ref().unwrap().pdf(&html) {
                Ok(bytes) => bytes,
                Err(e) => {
                    printer = None;
                    return Err(e);
                }
            };
            if let Some((settings, smtp)) = &mail {
                let message = settings.message(nv, &job.period, pdf)?;
                smtp.send(&message).map_err(|e| e.to_string())?;
                Ok(json!({"maNV":nv.code,"hoTen":nv.ho_ten,"email":nv.email}))
            } else if job.action == Action::Preview {
                let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
                let path = tmp.path().join("Phieu-luong.pdf");
                fs::write(&path, pdf).map_err(|e| e.to_string())?;
                desktop::open(&path.to_string_lossy())?;
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(900));
                    drop(tmp);
                });
                Ok(json!(true))
            } else {
                let path = folder.as_ref().unwrap().join(nv.filename());
                desktop::atomic_save(&path, &pdf)?;
                Ok(json!(path))
            }
        };
        match process() {
            Ok(result) => successes.push(result),
            Err(e) if job.action == Action::Preview => return Err(e),
            Err(e) => failures
                .push(json!({"maNV":nv.code,"hoTen":nv.ho_ten,"email":nv.email,"message":e})),
        }
        if job.action != Action::Preview {
            let event = if mail.is_some() {
                "email-progress"
            } else {
                "pdf-progress"
            };
            let _ = app.emit_to(
                "main",
                event,
                json!({"daXong":pos+1,"tongSo":total,"maNV":nv.code,"hoTen":nv.ho_ten}),
            );
        }
    }
    Ok(json!({"thanhCong":successes,"loi":failures,"tongSo":total}))
}

#[tauri::command]
pub async fn portal_chunk(
    app: AppHandle,
    revision: u64,
    indexes: Vec<usize>,
    period: Period,
) -> Result<Vec<Value>, String> {
    if indexes.len() > 25 {
        return Err("Mỗi lần tối đa 25 phiếu.".into());
    }
    let rows: Arc<Vec<Employee>> = app
        .state::<Mutex<Book>>()
        .lock()
        .map_err(|e| e.to_string())?
        .snapshot(revision, &indexes)?;
    let logo = app
        .state::<Mutex<Desktop>>()
        .lock()
        .map_err(|e| e.to_string())?
        .logo_src();
    Ok(indexes.iter().map(|&i|{
        let e=&rows[i];
        json!({"maNV":e.code,"hoTen":e.ho_ten,"boPhan":e.bo_phan,"coSo":e.co_so,"khoi":e.khoi,"chucVu":e.chuc_vu,
            "thangNam":period.thang_nam,"tenCongTy":period.ten_cong_ty,
            "thucNhan":e.thuc_nhan,"tongThuNhap":e.tong_thu_nhap,"tongKhauTru":e.tong_khau_tru,
            "luongChinhThuc":e.amounts[7],"luongThuViec":e.amounts[8],"html":e.html(&period,&logo)})
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds_mail_without_network() {
        let m = Mail {
            tai_khoan_gmail: CredentialsInput {
                email: "hr@example.invalid".into(),
                mat_khau_ung_dung: "fake".into(),
            },
            tieu_de: "Payslip {{maNhanVien}}".into(),
            noi_dung: "<p>{{hoTen}}</p>".into(),
        };
        let (mut rows, ..) = crate::excel::read(std::path::Path::new(
            "../template/mau-danh-sach-nhan-vien.xlsx",
        ))
        .unwrap();
        rows[0].email = "employee@example.invalid".into();
        let p = Period {
            ten_cong_ty: "Demo".into(),
            thang_nam: "10/2026".into(),
            ngay_xuat: "1/10/2026".into(),
        };
        let bytes = m
            .message(&rows[0], &p, b"%PDF-1.7".to_vec())
            .unwrap()
            .formatted();
        let email = String::from_utf8_lossy(&bytes);
        assert!(email.contains("application/pdf") && email.contains("employee@example.invalid"));
        assert!(!email.contains("{{maNhanVien}}"));
    }
}
