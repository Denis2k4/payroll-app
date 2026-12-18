// Included only in the smoke-test build. The driver supplies synthetic XLS and XLSX files.
(async () => {
  const result = {};
  const check = (condition, message) => { if (!condition) throw new Error(message); };
  try {
    $("thangNam").value = "12/2026";
    $("tenCongTy").value = "Công ty thử nghiệm";
    const legacy = await window.api.docFileExcelPath("synthetic.xls");
    check(legacy.data.length === 3 && legacy.data[0].thucNhan === 1234567, "XLS");
    const start = performance.now();
    await xuLyDocFileExcel("synthetic.xlsx");
    void document.body.offsetHeight;
    result.importMs = Math.round(performance.now() - start);
    result.employees = danhSachNhanVien.length;
    check(result.employees === 5000, $("trangThai").textContent);
    check(validationResult.isClean, "Unexpected validation errors");
    check(document.querySelectorAll(".row-chk").length === 50, "Preview page");
    check(!document.querySelector(".row-chk-pdf"), "Hidden PDF table was rendered early");
    document.querySelector(".row-chk").click();
    const beforeTab = performance.now();
    switchTab("pdf");
    void document.body.offsetHeight;
    result.pdfTabMs = Math.round(performance.now() - beforeTab);
    check(document.querySelector(".row-chk-pdf").checked, "Shared selection");
    employeePages.get("bangNhanVienPdfBody").next.click();
    check(document.querySelector(".row-chk-pdf").dataset.index === "50", "Second page");
    document.querySelector(".row-chk-pdf").click();
    check(selectedIndexes.size === 2 && selectedIndexes.has(50), "Cross-page selection");
    $("chkAllPdf").click();
    check(selectedIndexes.size === 5000, "Select full list");
    $("chkAllPdf").click();
    check(!selectedIndexes.size, "Deselect full list");
    $("locBoPhanPdf").value = "Ban 1";
    $("locBoPhanPdf").dispatchEvent(new Event("change", { bubbles: true }));
    $("chkAllPdf").click();
    check(selectedIndexes.size === 250 && [...selectedIndexes].every(i => i % 20 === 1), "Filter across pages");
    switchTab("email");
    check(document.querySelectorAll(".row-chk-email").length === 50, "Email page");
    switchTab("portal");
    check(document.querySelectorAll(".row-chk-portal").length === 50, "Portal page");
    const payload = { tenCongTy: "Công ty thử nghiệm", thangNam: "12/2026" };
    const page = await window.__TAURI__.core.invoke("portal_chunk", {
      revision: 2, indexes: [0, 50], period: { ...payload, ngayXuat: "1/12/2026" }
    });
    check(page[1].html.includes("NV0051") && page[0].html.includes("1.234.567"), "Portal mismatch");
    check(page[0].html.includes("Nguyễn Văn Mẫu") && !page[0].html.includes("{{"), "Vietnamese template");
    result.portalBytes = new TextEncoder().encode(JSON.stringify(page[0])).length;
    await window.api.luuCauHinh({ tenCongTy: "Demo", emailMatKhauUngDung: "not-a-secret" });
    check((await window.api.taiCauHinh()).tenCongTy === "Demo", "Settings round trip");
    await window.api.xoaCauHinh();
    const beforePDF = performance.now();
    const exportResult = await window.api.xuatPdf({ ...payload, danhSach: [danhSachNhanVien[0], danhSachNhanVien[50]] });
    result.pdfMs = Math.round(performance.now() - beforePDF);
    check(exportResult.thanhCong.length === 2, JSON.stringify(exportResult.loi));
    result.ok = true;
  } catch (error) {
    result.ok = false;
    result.error = String(error);
    result.stack = error.stack;
  }
  await window.__TAURI__.event.emit("smoke-finished", result);
})();
