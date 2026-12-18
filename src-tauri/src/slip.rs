use crate::excel::Employee;
use serde::Deserialize;

const TEMPLATE: &str = include_str!("../../template/payslip-template.html");
const INCOME: &[(usize, &str)] = &[
    (18, "Lương theo ngày công thực tế"),
    (19, "Phụ cấp trách nhiệm"),
    (23, "Lương làm thêm giờ (OT)"),
    (24, "Lương ngày lễ"),
    (21, "Phụ cấp ca đêm"),
    (22, "Phụ cấp ca đêm Lễ"),
    (25, "Tiền ăn ca"),
    (26, "Tiền gửi xe"),
    (27, "Hỗ trợ điện thoại"),
    (28, "Hỗ trợ đi lại"),
    (31, "Tiền sinh nhật"),
    (29, "Hỗ trợ khác"),
    (34, "Thưởng nghỉ lễ"),
    (32, "Thưởng dịch vụ hàng tháng (Service charge)"),
    (33, "Thưởng hoa hồng Spa"),
    (30, "Hỗ trợ nắng nóng (05-09)"),
    (20, "Thưởng KPI"),
    (41, "Truy lĩnh/Các khoản khác"),
];
const DEDUCTIONS: &[(usize, &str)] = &[
    (36, "Khấu trừ đi muộn về sớm"),
    (37, "Bảo hiểm xã hội"),
    (38, "Thuế TNCN"),
    (39, "Truy thu/Các khoản tạm ứng"),
];

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Period {
    pub ten_cong_ty: String,
    pub thang_nam: String,
    pub ngay_xuat: String,
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn money(n: f64) -> String {
    let rounded = (n + 0.5).floor();
    let raw = format!("{:.0}", rounded.abs());
    let mut out = if rounded < 0. {
        "-".to_owned()
    } else {
        String::new()
    };
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i) % 3 == 0 {
            out.push('.')
        }
        out.push(ch);
    }
    out
}

fn days(n: f64) -> String {
    format!("{n:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

// Single-pass expansion prevents an employee's text from being reinterpreted as template syntax.
fn expand(mut template: &str, value: impl Fn(&str) -> String) -> String {
    let mut output = String::with_capacity(template.len() + 2048);
    while let Some((before, tail)) = template.split_once("{{") {
        let Some((key, after)) = tail.split_once("}}") else {
            break;
        };
        output.push_str(before);
        output.push_str(&value(key));
        template = after;
    }
    output.push_str(template);
    output
}

impl Employee {
    pub fn filename(&self) -> String {
        let clean = |s: &str| {
            s.trim()
                .replace(|c: char| c.is_control() || "\\/:*?\"<>|".contains(c), "_")
        };
        format!("PL_{}_{}.pdf", clean(&self.code), clean(&self.ho_ten))
    }
    fn text<'a>(&'a self, p: &'a Period, key: &str) -> Option<&'a str> {
        Some(match key {
            "tenCongTy" => {
                if p.ten_cong_ty.trim().is_empty() {
                    "CÔNG TY"
                } else {
                    &p.ten_cong_ty
                }
            }
            "thangNam" => &p.thang_nam,
            "ngayXuat" => &p.ngay_xuat,
            "hoTen" => &self.ho_ten,
            "maNhanVien" | "soPhieuLuong" => &self.code,
            "khoi" => &self.khoi,
            "coSo" => &self.co_so,
            "boPhan" => &self.bo_phan,
            "chucVu" => &self.chuc_vu,
            _ => return None,
        })
    }
    pub fn message(&self, p: &Period, template: &str, html: bool) -> String {
        expand(template, |key| match self.text(p, key) {
            Some(s) if html => escape(s),
            Some(s) => s.to_owned(),
            None => format!("{{{{{key}}}}}"),
        })
    }
    pub fn html(&self, p: &Period, logo: &str) -> String {
        let a = &self.amounts;
        let table = |columns: &[(usize, &str)]| {
            columns
                .iter()
                .map(|&(i, label)| {
                    format!(
                        "<tr><td>{label}</td><td class=\"amount\">{}</td></tr>",
                        money(a[i])
                    )
                })
                .collect::<String>()
        };
        expand(TEMPLATE, |key| {
            if let Some(s) = self.text(p, key) {
                return escape(s);
            }
            match key {
                "logoSrc" => escape(logo),
                "luongChinhThuc" => money(a[7]),
                "luongThuViec" => money(a[8]),
                "congChuan" => days(a[9]),
                "congThuViec" => days(a[10]),
                "congChinhThuc" => days(a[11]),
                "congAl" => days(a[12]),
                "congClph" => days(a[13]),
                "congRr" => days(a[14]),
                "congPh" => days(a[15]),
                "ngayCongThucTe" => days(a[16]),
                "tongCong" => days(a[17]),
                "bangKhoanNhan" => table(INCOME),
                "bangKhoanKhauTru" => table(DEDUCTIONS),
                "tongThuNhap" => money(self.tong_thu_nhap),
                "tongKhauTru" => money(self.tong_khau_tru),
                "thucNhan" => money(self.thuc_nhan),
                "khoanKhacRow" => String::new(),
                "ghiChuBlock" if !self.note.is_empty() => format!(
                    "<div class=\"note-row\"><span class=\"note-label\">Ghi chú:</span> {}</div>",
                    escape(&self.note)
                ),
                _ => String::new(),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn template_escapes_and_formats() {
        let (mut rows, ..) = crate::excel::read(std::path::Path::new(
            "../template/mau-danh-sach-nhan-vien.xlsx",
        ))
        .unwrap();
        let p = Period {
            ten_cong_ty: "ABC & A".into(),
            thang_nam: "12/2026".into(),
            ngay_xuat: "1/12/2026".into(),
        };
        rows[0].ho_ten = "<Hà>".into();
        let html = rows[0].html(&p, "data:image/png;base64,AA==");
        assert!(!html.contains("{{"));
        assert!(
            html.contains("&lt;Hà&gt;")
                && html.contains("1.500.000")
                && html.contains("ABC &amp; A")
        );
        assert!(html.find("Thưởng KPI").unwrap() < html.find("Truy lĩnh/Các khoản khác").unwrap());
        assert_eq!(money(-1234567.), "-1.234.567");
        assert_eq!(days(2.50), "2.5");
    }
}
