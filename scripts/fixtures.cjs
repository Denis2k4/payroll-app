const path = require("node:path");
const fs = require("node:fs");
const XLSX = require("xlsx");
const { FULL_HEADER_COLUMNS } = require("../lib/validate");
const dir = process.argv[2];
fs.mkdirSync(dir, { recursive: true });
for (const [extension, n] of [["xls", 3], ["xlsx", 5000]]) {
  const rows = Array.from({ length: n }, (_, i) => {
    const row = Array(45).fill(0);
    row.splice(0, 7, i + 1, "NV" + String(i + 1).padStart(4, "0"), "Khối A", "Cơ sở A",
      "Ban " + (i % 20), "Nguyễn Văn Mẫu " + i, "Nhân viên");
    row[7] = 5000000;
    row[9] = 26;
    row[11] = 25.5;
    row[35] = 2000000;
    row[40] = 123;
    row[41] = 145;
    row[42] = 1234567 + i;
    row[43] = "Ghi chú mẫu";
    row[44] = "test" + i + "@example.invalid";
    return row;
  });
  const sheet = XLSX.utils.aoa_to_sheet([FULL_HEADER_COLUMNS.map(c => c.label), ...rows]);
  const workbook = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(workbook, sheet, "Payroll");
  XLSX.writeFile(workbook, path.join(dir, "synthetic." + extension), { compression: true });
}
