use calamine::{open_workbook_auto, Data, Reader};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Column {
    index: usize,
    label: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    is_numeric: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Employee {
    pub stt: usize,
    #[serde(rename = "maNV")]
    pub code: String,
    pub khoi: String,
    pub co_so: String,
    pub bo_phan: String,
    pub ho_ten: String,
    pub chuc_vu: String,
    pub email: String,
    pub tong_thu_nhap: f64,
    pub tong_khau_tru: f64,
    pub thuc_nhan: f64,
    // Keep the full payslip in Rust. Only send fields used by the tables to WebView2.
    #[serde(skip)]
    pub amounts: [f64; 43],
    #[serde(skip)]
    pub note: String,
}

#[derive(Default)]
pub struct Book {
    pub revision: u64,
    pub rows: Arc<Vec<Employee>>,
}

impl Book {
    pub fn snapshot(&self, revision: u64, indexes: &[usize]) -> Result<Arc<Vec<Employee>>, String> {
        if self.revision != revision
            || indexes.is_empty()
            || indexes.iter().any(|&i| i >= self.rows.len())
        {
            return Err("Dữ liệu đã thay đổi. Vui lòng chọn lại nhân viên.".into());
        }
        Ok(self.rows.clone())
    }
}

fn cell(row: &[Data], i: usize) -> String {
    match row.get(i) {
        None | Some(Data::Empty) => String::new(),
        Some(Data::String(s)) => s.trim().to_owned(),
        Some(v) => v.to_string().trim().to_owned(),
    }
}

fn number(cell: Option<&Data>) -> Option<f64> {
    let n = match cell {
        Some(Data::Float(x)) => *x,
        Some(Data::Int(x)) => *x as f64,
        Some(Data::String(s)) if !s.trim().is_empty() => s.trim().replace(',', "").parse().ok()?,
        Some(Data::String(_)) | None | Some(Data::Empty) => 0.,
        _ => return None,
    };
    n.is_finite().then_some(n)
}

fn label(row: &[Data], i: usize) -> String {
    cell(row, i)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn read(path: &Path) -> Result<(Vec<Employee>, Value, Option<String>), String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "xls" | "xlsx") {
        return Err("Vui lòng chọn file .xls hoặc .xlsx.".into());
    }
    let mut workbook = open_workbook_auto(path).map_err(|e| format!("Không mở được Excel: {e}"))?;
    let sheet = workbook
        .worksheet_range_at(0)
        .ok_or("Không có sheet dữ liệu.")?
        .map_err(|e| format!("Không đọc được sheet đầu tiên: {e}"))?;
    if sheet.start().is_some_and(|(_, c)| c != 0) {
        return Err("Dữ liệu phải bắt đầu từ cột A theo mẫu.".into());
    }
    let rows: Vec<_> = sheet
        .rows()
        .filter(|r| {
            r.iter().any(|v| match v {
                Data::Empty => false,
                Data::String(s) => !s.trim().is_empty(),
                _ => true,
            })
        })
        .collect();
    parse(&rows)
}

fn parse(rows: &[&[Data]]) -> Result<(Vec<Employee>, Value, Option<String>), String> {
    let columns: Vec<Column> = serde_json::from_str(include_str!("../../lib/payroll-columns.json"))
        .map_err(|e| e.to_string())?;
    let mut best = (0, 0);
    for (i, row) in rows.iter().take(10).enumerate() {
        let score = columns
            .iter()
            .filter(|c| c.required && label(row, c.index) == c.label)
            .count();
        if score > best.0 {
            best = (score, i)
        }
    }
    let (start, warning) = if best.0 >= 3 {
        let header = rows[best.1];
        let missing = columns
            .iter()
            .filter(|c| label(header, c.index) != c.label)
            .map(|c| format!("{} ({})", c.index + 1, c.label))
            .collect::<Vec<_>>();
        (
            best.1 + 1,
            (!missing.is_empty()).then(|| format!("Thiếu hoặc sai cột: {}.", missing.join(", "))),
        )
    } else {
        (0,Some("Không nhận diện được tiêu đề. Đang đọc các cột theo vị trí, vui lòng kiểm tra dữ liệu.".into()))
    };
    let rows = &rows[start..];
    if rows.is_empty() {
        return Err("Không tìm thấy dòng dữ liệu nào trong file Excel.".into());
    }
    let mut counts = HashMap::new();
    for row in rows {
        *counts.entry(cell(row, 1)).or_insert(0usize) += 1
    }
    let (mut errors, mut warnings, mut err_rows, mut warn_rows) = (0, 0, 0, 0);
    let mut issues_by_row = vec![];
    let mut employees = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let mut issues = vec![];
        let mut issue = |level: &str, code: &str, message: String| {
            issues.push(json!({"level":level,"code":code,"message":message}));
        };
        if row.len() < columns.len() {
            issue(
                "error",
                "missing_columns",
                format!("Dòng chỉ có {}/{} cột.", row.len(), columns.len()),
            )
        }
        let mut a = [0.0; 43];
        for c in &columns {
            if c.required && cell(row, c.index).is_empty() {
                issue("error", "missing_value", format!("Thiếu {}", c.label))
            }
            if c.is_numeric {
                match number(row.get(c.index)) {
                    Some(n) => {
                        a[c.index] = n;
                        if n < 0. {
                            issue(
                                "warning",
                                "negative_value",
                                format!("Giá trị âm tại cột {} ({n})", c.label),
                            )
                        }
                    }
                    None => issue(
                        "error",
                        "invalid_number",
                        format!("Sai định dạng số tại cột {}", c.label),
                    ),
                }
            }
        }
        let code = cell(row, 1);
        if !code.is_empty() && counts[&code] > 1 {
            issue(
                "error",
                "duplicate_ma_nv",
                format!("Trùng mã nhân viên ({} lần)", counts[&code]),
            )
        }
        let ho_ten = cell(row, 5);
        if !issues.is_empty() {
            let n = issues.iter().filter(|i| i["level"] == "error").count();
            errors += n;
            warnings += issues.len() - n;
            if n > 0 {
                err_rows += 1
            } else {
                warn_rows += 1
            }
            issues_by_row.push(
                json!({"rowIndex":index,"stt":index+1,"maNV":code,"hoTen":ho_ten,"issues":issues}),
            );
        }
        employees.push(Employee {
            stt: index + 1,
            code,
            khoi: cell(row, 2),
            co_so: cell(row, 3),
            bo_phan: cell(row, 4),
            ho_ten,
            chuc_vu: cell(row, 6),
            email: cell(row, 44),
            note: cell(row, 43),
            amounts: a,
            tong_thu_nhap: a[35],
            tong_khau_tru: a[40],
            thuc_nhan: a[42],
        });
    }
    let validation = json!({"rows":issues_by_row,"totalRows":employees.len(),"rowsWithErrorsCount":err_rows,
        "rowsWithWarningsCount":warn_rows,"totalErrors":errors,"totalWarnings":warnings,"isClean":errors+warnings==0});
    Ok((employees, validation, warning))
}

#[tauri::command]
pub async fn import_excel(
    path: Option<String>,
    book: tauri::State<'_, Mutex<Book>>,
) -> Result<Option<Value>, String> {
    let loaded = tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = path.map(std::path::PathBuf::from).or_else(|| {
            rfd::FileDialog::new()
                .add_filter("Excel", &["xlsx", "xls"])
                .pick_file()
        }) else {
            return Ok::<_, String>(None);
        };
        Ok(Some((read(&path)?, path)))
    })
    .await
    .map_err(|e| e.to_string())??;
    let Some(((rows, validation, warning), path)) = loaded else {
        return Ok(None);
    };
    let mut book = book.lock().map_err(|e| e.to_string())?;
    book.revision += 1;
    book.rows = Arc::new(rows);
    Ok(Some(
        json!({"revision":book.revision,"filePath":path,"data":book.rows.as_ref(),
        "validation":validation,"formatWarning":warning}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workbook_totals_and_leave() {
        let (rows, checks, warning) =
            read(Path::new("../template/mau-danh-sach-nhan-vien.xlsx")).unwrap();
        assert_eq!(warning, None);
        assert_eq!(checks["isClean"], true);
        let e = &rows[0];
        assert_eq!(
            (e.tong_thu_nhap, e.tong_khau_tru, e.thuc_nhan),
            (16., 123., 1500000.)
        );
        assert_eq!(&e.amounts[12..16], &[1., 2., 3., 11.]);
        assert_eq!(e.amounts[41], 145.);
    }
    #[test]
    fn malformed_duplicate_and_negative_rows() {
        let mut row = vec![Data::String("x".into()); 45];
        row[7..43].fill(Data::Int(1));
        row[8] = Data::String("invalid".into());
        row[9] = Data::Float(-2.);
        row[42] = Data::String("1,234,567".into());
        let (r, c, w) = parse(&[&row, &row]).unwrap();
        assert!(w.is_some());
        assert_eq!(r[0].thuc_nhan, 1234567.);
        assert_eq!(c["totalErrors"], 4);
        assert_eq!(c["totalWarnings"], 2);
        assert_eq!(c["rowsWithErrorsCount"], 2);
    }
}
