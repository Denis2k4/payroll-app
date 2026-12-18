// Match the renderer's API while keeping the workbook and printing in Rust.
(() => {
  const { core, event } = window.__TAURI__;
  const portal = window.hehePortal;
  let revision = 0;
  let portalProgress = () => {};
  const invoke = async (command, args = {}) => {
    try { return await core.invoke(command, args); }
    catch (error) { throw new Error(String(error)); }
  };
  const listen = (name) => (handler) => {
    const unlisten = event.listen(name, ({ payload }) => handler(payload));
    return () => unlisten.then(stop => stop());
  };
  const choose = (action) => () => invoke("choose", { action });
  const settings = (action) => (data = null) => invoke("settings", { action, data });
  async function importExcel(path = null) {
    const result = await invoke("import_excel", { path });
    if (result) revision = result.revision;
    return result;
  }
  const period = ({ tenCongTy, thangNam }) => ({
    tenCongTy, thangNam, ngayXuat: new Date().toLocaleDateString("vi-VN"),
  });
  const run = (action, payload) => {
    const { nhanVien, danhSach, taiKhoanGmail, tieuDe, noiDung } = payload;
    return invoke("run_job", { job: {
      action, revision, indexes: (danhSach || [nhanVien]).map(nv => nv.stt - 1),
      period: period(payload),
      mail: action === "email" ? { taiKhoanGmail, tieuDe, noiDung } : null,
    } });
  };
  const remote = (method, key) => async (payload) => {
    try {
      const result = await portal[method](payload);
      return key ? { ok: true, [key]: result } : { ok: true, ...result };
    } catch (err) {
      return { ok: false, error: String(err.message || err) };
    }
  };

  window.api = {
    chonFileExcel: () => importExcel(),
    docFileExcelPath: importExcel,
    taiFileMau: choose("template"),
    chonLogo: choose("logo"),
    xoaLogo: settings("resetLogo"),
    chonThuMucLuu: choose("folder"),
    xuatPdf: (payload) => run("export", payload),
    xemTruocPdf: (payload) => run("preview", payload),
    onXuatPdfTienDo: listen("pdf-progress"),
    guiEmailHangLoat: (payload) => run("email", payload),
    guiEmail: async (payload) => {
      const { loi, thanhCong } = await run("email", payload);
      return loi.length ? { ok: false, error: loi[0].message } : { ok: true, email: thanhCong[0].email };
    },
    onGuiEmailTienDo: listen("email-progress"),
    luuCauHinh: settings("save"),
    taiCauHinh: settings("load"),
    xoaCauHinh: settings("clear"),
    moLinkNgoai: (url) => invoke("open_url", { url }),
    kiemTraCapNhat: () => invoke("open_url", { url: "https://github.com/Denis2k4/payroll-app/releases" }),
    onUploadPortalTienDo: (callback) => { portalProgress = callback; },
    async uploadToPortal(payload) {
      const { selectedIndexes, danhSachNhanVien, supabaseUrl, serviceRoleKey } = payload;
      const batch = { period: period(payload), revision };
      const employees = selectedIndexes.map(index => ({
        ...danhSachNhanVien[index], ...batch.period, index,
      }));
      const codes = new Set(employees.map(emp => emp.maNV.trim().toUpperCase()));
      if (codes.has("") || codes.size !== employees.length) {
        return { ok: false, error: "Cần sửa mã nhân viên trống hoặc trùng trước khi upload." };
      }
      const results = await portal.uploadToPortal({
        supabaseUrl, serviceRoleKey, employees,
        prepareChunk: chunk => invoke("portal_chunk", { ...batch, indexes: chunk.map(emp => emp.index) }),
        onProgress: (daXong, tongSo, maNV, trangThai) => portalProgress({ daXong, tongSo, maNV, trangThai }),
      });
      return { ok: true, results };
    },
    layDanhSachPhieuLuongPortal: remote("fetchPayslips", "data"),
    thuHoiPhieuLuongPortal: remote("revokePayslips"),
    khoiPhucPhieuLuongPortal: remote("restorePayslips"),
    xoaPhieuLuongPortal: remote("deletePayslips"),
    laySignedUrlPhieuLuong: remote("createSignedUrl"),
    layDanhSachTaiKhoanPortal: remote("fetchAccounts", "data"),
    taoTaiKhoanPortal: remote("createAccountForEmployee"),
    taoTaiKhoanHangLoatPortal: remote("createAccountsBatch"),
    datLaiMatKhauPortal: remote("resetPassword"),
    datLaiMatKhauHangLoatPortal: remote("resetPasswordsBatch"),
    khoaTaiKhoanPortal: remote("toggleBanAccount"),
    xoaTaiKhoanPortal: remote("deleteAccount"),
    xoaTaiKhoanHangLoatPortal: remote("deleteAccountsBatch"),
    luuNhanVienPortal: remote("upsertEmployee"),
  };
  event.listen("tauri://drag-enter", () => document.getElementById("dropzoneArea")?.classList.add("dragover"));
  event.listen("tauri://drag-leave", () => document.getElementById("dropzoneArea")?.classList.remove("dragover"));
  event.listen("tauri://drag-drop", ({ payload }) => {
    document.getElementById("dropzoneArea")?.classList.remove("dragover");
    const path = payload.paths?.[0];
    if (path && typeof xuLyDocFileExcel === "function") xuLyDocFileExcel(path);
  });
})();
