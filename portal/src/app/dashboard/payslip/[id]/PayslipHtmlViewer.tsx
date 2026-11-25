'use client'

import { useRef, useState, useEffect } from 'react'
import Link from 'next/link'

interface PayslipHtmlViewerProps {
  html: string
  maNV: string
  periodLabel: string
  tenCongTy?: string
}

export function formatMaNV(code?: string | null): string {
  if (!code) return ''
  return String(code).trim().replace(/lsf/gi, 'LSF')
}

// CSS Responsive nâng cao cho giao diện xem phiếu lương (Tối ưu cho cả Desktop, Mobile & In ấn)
const RESPONSIVE_PAYSLIP_CSS = `
  /* Modern font & reset for screen display */
  @media screen {
    html, body {
      font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif !important;
      background: #ffffff !important;
      color: #1e293b !important;
      -webkit-font-smoothing: antialiased;
      -moz-osx-font-smoothing: grayscale;
    }
    .sheet, .section, .payslip-wrapper {
      width: 100% !important;
      max-width: 820px !important;
      margin: 0 auto !important;
    }
  }

  /* Giao diện tối ưu toàn diện cho Điện Thoại (< 768px) */
  @media screen and (max-width: 767px) {
    body {
      margin: 0 !important;
      padding: 12px 10px 24px !important;
      font-size: 11.5px !important;
      line-height: 1.4 !important;
    }

    .sheet, .section, .payslip-wrapper {
      width: 100% !important;
      max-width: 100% !important;
      margin: 0 !important;
    }

    /* 1. Header phiếu lương trên điện thoại: Căn giữa gọn gàng, logo và tên công ty nổi bật */
    .header {
      display: flex !important;
      flex-direction: column !important;
      align-items: center !important;
      text-align: center !important;
      gap: 5px !important;
      padding-bottom: 8px !important;
      margin-bottom: 6px !important;
      border-bottom: 1.5px solid var(--line, #e2e8f0) !important;
    }

    .header-center {
      order: 1 !important;
      display: flex !important;
      flex-direction: column !important;
      align-items: center !important;
      width: 100% !important;
    }

    .logo {
      height: 32px !important;
      max-width: 180px !important;
      object-fit: contain !important;
      margin-bottom: 3px !important;
    }

    .company {
      font-size: 11.5px !important;
      font-weight: 700 !important;
      color: var(--primary, #1e3a8a) !important;
      text-align: center !important;
      line-height: 1.3 !important;
      letter-spacing: 0.2px !important;
    }

    .title {
      order: 2 !important;
      margin: 4px 0 !important;
      text-align: center !important;
      width: 100% !important;
    }

    .title h2 {
      font-size: 15px !important;
      font-weight: 800 !important;
      color: var(--primary, #1e3a8a) !important;
      letter-spacing: 0.4px !important;
      line-height: 1.3 !important;
    }

    .meta-top {
      order: 3 !important;
      display: inline-flex !important;
      flex-direction: row !important;
      flex-wrap: wrap !important;
      justify-content: center !important;
      align-items: center !important;
      gap: 12px !important;
      font-size: 10px !important;
      color: #64748b !important;
      background: #f8fafc !important;
      padding: 4px 12px !important;
      border-radius: 999px !important;
      border: 1px solid #e2e8f0 !important;
      margin-top: 2px !important;
      line-height: 1.4 !important;
    }

    .meta-top span {
      display: inline-block !important;
    }

    .meta-label {
      font-weight: 600 !important;
      color: #475569 !important;
      margin-right: 3px !important;
    }

    .meta-value {
      color: #1e293b !important;
      font-weight: 600 !important;
    }

    /* 2. Bảng thông tin nhân viên: Cố định layout 4 cột cân đối, không tràn viền */
    .info-table {
      width: 100% !important;
      table-layout: fixed !important;
      border-collapse: separate !important;
      border-spacing: 0 !important;
      border: 1px solid var(--line, #e2e8f0) !important;
      border-radius: 10px !important;
      overflow: hidden !important;
      margin-bottom: 10px !important;
      box-shadow: 0 1px 3px rgba(0,0,0,0.02) !important;
    }

    .info-table th {
      width: 24% !important;
      padding: 6px 4px !important;
      font-size: 10.5px !important;
      font-weight: 600 !important;
      background: #f0f7ff !important;
      color: #1e3a8a !important;
      text-align: center !important;
      vertical-align: middle !important;
      border: 1px solid var(--line, #e2e8f0) !important;
    }

    .info-table td {
      width: 26% !important;
      padding: 6px 5px !important;
      font-size: 11px !important;
      font-weight: 600 !important;
      color: #0f172a !important;
      text-align: center !important;
      vertical-align: middle !important;
      border: 1px solid var(--line, #e2e8f0) !important;
      word-break: break-word !important;
    }

    /* 3. Bảng chấm công: Hỗ trợ cuộn ngang mượt mà, giữ bảng rộng rõ ràng không bị nén vỡ chữ */
    .attendance-scroll-wrapper {
      width: 100% !important;
      overflow-x: auto !important;
      -webkit-overflow-scrolling: touch !important;
      margin-bottom: 12px !important;
      border: 1px solid var(--line, #e2e8f0) !important;
      border-radius: 10px !important;
      background: #ffffff !important;
      box-shadow: 0 1px 3px rgba(0,0,0,0.02) !important;
    }

    .mobile-swipe-hint {
      display: flex !important;
      align-items: center !important;
      justify-content: flex-end !important;
      gap: 5px !important;
      padding: 5px 10px !important;
      font-size: 10.5px !important;
      font-weight: 600 !important;
      color: #0284c7 !important;
      background: #f0f9ff !important;
      border-bottom: 1px solid #e0f2fe !important;
    }

    .attendance-table {
      min-width: 580px !important;
      width: 100% !important;
      border-collapse: separate !important;
      border-spacing: 0 !important;
      border: none !important;
      margin-bottom: 0 !important;
      border-radius: 0 !important;
    }

    .attendance-table th, .attendance-table td {
      padding: 6px 5px !important;
      font-size: 11px !important;
      border: 1px solid var(--line, #e2e8f0) !important;
    }

    .attendance-table th {
      font-size: 10px !important;
    }

    .attendance-table .label-col {
      font-size: 11px !important;
      font-weight: 700 !important;
      letter-spacing: 0.5px !important;
    }

    .attendance-table .total-cong {
      font-size: 12.5px !important;
      font-weight: 700 !important;
    }

    /* 4. Bảng lương chi tiết: Rộng rãi, dễ đọc, làm nổi bật Thực Nhận */
    .section {
      margin-top: 4px !important;
    }

    .section-title {
      font-size: 11.5px !important;
      font-weight: 700 !important;
      letter-spacing: 0.5px !important;
      padding: 6px 12px !important;
      border-radius: 10px 10px 0 0 !important;
      background: linear-gradient(135deg, #1e3a8a, #2563eb) !important;
    }

    .compact {
      width: 100% !important;
      border-collapse: collapse !important;
      border: 1px solid var(--line, #e2e8f0) !important;
      border-top: none !important;
      border-radius: 0 0 10px 10px !important;
      overflow: hidden !important;
      box-shadow: 0 1px 3px rgba(0,0,0,0.02) !important;
    }

    .compact th {
      padding: 7px 10px !important;
      font-size: 11px !important;
      font-weight: 700 !important;
      background: #f8fafc !important;
      color: #334155 !important;
    }

    .compact td {
      padding: 7px 10px !important;
      font-size: 11.5px !important;
      line-height: 1.4 !important;
      color: #1e293b !important;
    }

    .compact .group-row td {
      padding: 8px 10px !important;
      font-size: 11.5px !important;
      font-weight: 700 !important;
      background: #f0f7ff !important;
      color: #0369a1 !important;
      border-top: 1px solid #bae6fd !important;
      border-bottom: 1px solid #bae6fd !important;
    }

    .compact .total-row td {
      padding: 9px 10px !important;
      font-size: 12px !important;
      font-weight: 700 !important;
      background: #f8fafc !important;
      color: #0f172a !important;
      border-top: 1.5px solid #cbd5e1 !important;
      border-bottom: 1.5px solid #cbd5e1 !important;
    }

    .compact .net-row td {
      padding: 11px 12px !important;
      font-size: 13px !important;
      font-weight: 800 !important;
      background: linear-gradient(135deg, #059669, #047857) !important;
      color: #ffffff !important;
      border-top: 2px solid #065f46 !important;
    }

    .compact .amount {
      font-size: 12px !important;
      font-weight: 700 !important;
      color: #0f172a !important;
    }

    .compact .net-row .amount {
      font-size: 15px !important;
      font-weight: 800 !important;
      color: #ffffff !important;
    }

    /* 5. Ghi chú & Bảo mật */
    .notes {
      margin-top: 12px !important;
      padding: 9px 12px !important;
      border-radius: 8px !important;
      background: #f8fafc !important;
      border-left: 3px solid #3b82f6 !important;
      font-size: 10px !important;
      line-height: 1.45 !important;
      color: #64748b !important;
    }
  }

  /* Khi in ra giấy hoặc lưu PDF: Giữ chuẩn 100% nguyên gốc trang in A4 */
  @media print {
    body {
      margin: 0 !important;
      padding: 0 !important;
      background: #ffffff !important;
    }
    .mobile-swipe-hint {
      display: none !important;
    }
    .attendance-scroll-wrapper {
      overflow: visible !important;
      border: none !important;
      box-shadow: none !important;
      margin-bottom: 0 !important;
    }
    .attendance-table {
      min-width: 100% !important;
      width: 100% !important;
    }
    .payslip-wrapper, .sheet, .section {
      max-width: 100% !important;
      width: 100% !important;
    }
  }
`

function buildEnhancedHtml(rawHtml: string): string {
  let processed = rawHtml || ''

  // 1. Tự động bọc bảng chấm công trong container cuộn ngang mượt mà cho điện thoại
  if (
    processed.includes('attendance-table') &&
    !processed.includes('attendance-scroll-wrapper')
  ) {
    processed = processed.replace(
      /(<table[^>]*class="[^"]*attendance-table[^"]*"[\s\S]*?<\/table>)/i,
      '<div class="attendance-scroll-wrapper"><div class="mobile-swipe-hint"><span>↔ Vuốt sang để xem đầy đủ chấm công</span></div>$1</div>'
    )
  }

  // 2. Chèn CSS responsive vào thẻ <head> nếu có, hoặc tạo cấu trúc trang chuẩn
  const styleTag = `<style id="hehehr-responsive-style">${RESPONSIVE_PAYSLIP_CSS}</style>`
  const viewportTag = `<meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=5.0, user-scalable=yes">`

  if (processed.includes('</head>')) {
    // Thay thế hoặc bổ sung viewport & styles vào head
    if (processed.includes('<meta name="viewport"')) {
      processed = processed.replace(/<meta name="viewport"[^>]*>/i, viewportTag)
    } else {
      processed = processed.replace('</head>', `${viewportTag}</head>`)
    }
    processed = processed.replace('</head>', `${styleTag}</head>`)
    return processed
  }

  return `<!DOCTYPE html>
<html lang="vi">
<head>
  <meta charset="utf-8">
  ${viewportTag}
  ${styleTag}
</head>
<body>
  <div class="payslip-wrapper">
    ${processed}
  </div>
</body>
</html>`
}

export default function PayslipHtmlViewer({
  html,
  maNV,
  periodLabel,
  tenCongTy,
}: PayslipHtmlViewerProps) {
  const iframeRef = useRef<HTMLIFrameElement>(null)
  const [zoom, setZoom] = useState(1.0)
  const [iframeHeight, setIframeHeight] = useState(1000)

  // Đảm bảo zoom = 1.0 vì giao diện đã responsive tự động
  useEffect(() => {
    setZoom(1.0)
  }, [])

  const enhancedHtml = buildEnhancedHtml(html)

  // Điều chỉnh chiều cao iframe tự động theo nội dung thực tế
  const handleIframeLoad = () => {
    const updateHeight = () => {
      try {
        const doc = iframeRef.current?.contentDocument || iframeRef.current?.contentWindow?.document
        if (doc?.body) {
          const h = Math.max(doc.body.scrollHeight, doc.documentElement.scrollHeight, 800)
          setIframeHeight(h + 30)
        }
      } catch {
        setIframeHeight(1100)
      }
    }

    updateHeight()
    // Chờ font và hình ảnh tải xong để cập nhật chiều cao chính xác
    setTimeout(updateHeight, 350)

    // Nếu có query param ?action=print thì tự mở hộp thoại in
    if (typeof window !== 'undefined') {
      const params = new URLSearchParams(window.location.search)
      if (params.get('action') === 'print') {
        setTimeout(handlePrint, 500)
      }
    }
  }

  // Xử lý in / lưu thành PDF
  const handlePrint = () => {
    if (!iframeRef.current?.contentWindow) return
    try {
      iframeRef.current.contentWindow.focus()
      iframeRef.current.contentWindow.print()
    } catch {
      window.print()
    }
  }

  return (
    <div className="min-h-screen bg-gray-100 flex flex-col">
      {/* Thanh công cụ Header */}
      <header className="bg-white border-b border-gray-200 sticky top-0 z-30 shadow-sm">
        <div className="max-w-6xl mx-auto px-3 sm:px-4 py-2.5 sm:py-3 flex items-center justify-between gap-2 sm:gap-3">
          {/* Nút quay lại */}
          <Link
            href="/dashboard"
            className="inline-flex items-center justify-center gap-1.5 w-9 h-9 sm:w-auto sm:px-3 sm:py-1.5 rounded-xl text-sm font-medium text-gray-700 bg-gray-50 border border-gray-200 hover:bg-emerald-50 hover:text-emerald-700 hover:border-emerald-300 transition-all flex-shrink-0"
            title="Quay lại danh sách"
          >
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
            </svg>
            <span className="hidden sm:inline">Danh sách</span>
          </Link>

          {/* Tiêu đề & Thông tin */}
          <div className="text-center min-w-0 flex-1 px-1">
            <h1 className="text-sm sm:text-base font-bold text-gray-900 truncate">
              Phiếu lương {periodLabel}
            </h1>
            <p className="text-[11px] sm:text-xs text-gray-500 truncate">
              Mã NV: <span className="font-semibold text-gray-700">{formatMaNV(maNV)}</span>
              {tenCongTy && <span className="hidden sm:inline"> · {tenCongTy}</span>}
            </p>
          </div>

          {/* Thanh tác vụ: Zoom & In */}
          <div className="flex items-center gap-1.5 sm:gap-2 flex-shrink-0">
            {/* Bộ điều khiển thu phóng (chỉ hiển thị trên máy tính) */}
            <div className="hidden md:inline-flex items-center border border-gray-200 rounded-xl overflow-hidden bg-gray-50 text-xs">
              <button
                type="button"
                onClick={() => setZoom((z) => Math.max(0.6, Math.round((z - 0.1) * 10) / 10))}
                className="px-2.5 py-1.5 hover:bg-gray-100 text-gray-700 font-bold"
                title="Thu nhỏ"
              >
                −
              </button>
              <span className="px-2 py-1.5 font-semibold text-gray-600 min-w-[50px] text-center bg-white border-x border-gray-200">
                {Math.round(zoom * 100)}%
              </span>
              <button
                type="button"
                onClick={() => setZoom((z) => Math.min(1.8, Math.round((z + 0.1) * 10) / 10))}
                className="px-2.5 py-1.5 hover:bg-gray-100 text-gray-700 font-bold"
                title="Phóng to"
              >
                +
              </button>
            </div>

            {/* Nút In phiếu lương */}
            <button
              type="button"
              onClick={handlePrint}
              className="inline-flex items-center gap-1.5 px-3 sm:px-4 py-1.5 sm:py-2 rounded-xl text-xs sm:text-sm font-semibold text-white bg-gradient-to-r from-emerald-600 to-teal-600 hover:from-emerald-700 hover:to-teal-700 shadow-sm active:scale-95 transition-all"
              title="In phiếu lương"
            >
              <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 17h2a2 2 0 002-2v-4a2 2 0 00-2-2H5a2 2 0 00-2 2v4a2 2 0 002 2h2m2 4h6a2 2 0 002-2v-4a2 2 0 00-2-2H9a2 2 0 00-2 2v4a2 2 0 002 2zm8-12V5a2 2 0 00-2-2H9a2 2 0 00-2 2v4h10z" />
              </svg>
              <span>In<span className="hidden sm:inline"> phiếu lương</span></span>
            </button>
          </div>
        </div>
      </header>

      {/* Vùng hiển thị phiếu lương */}
      <main className="flex-1 overflow-y-auto px-2 py-3 sm:p-6 flex justify-center items-start">
        <div
          className="bg-white rounded-xl sm:rounded-2xl shadow-sm sm:shadow-md border border-gray-200 transition-transform origin-top w-full max-w-[860px] overflow-hidden"
          style={{
            transform: zoom !== 1 ? `scale(${zoom})` : 'none',
            marginBottom: zoom > 1 ? `${(zoom - 1) * iframeHeight}px` : 0,
          }}
        >
          <iframe
            ref={iframeRef}
            srcDoc={enhancedHtml}
            onLoad={handleIframeLoad}
            style={{
              width: '100%',
              height: `${iframeHeight}px`,
              border: 'none',
              display: 'block',
            }}
            title={`Phiếu lương ${maNV}`}
          />
        </div>
      </main>
    </div>
  )
}
