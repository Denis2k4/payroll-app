// This WebView is private to a batch. Finish layout before asking WebView2 to print.
window.renderPayslip = async (html, nonce) => {
  try {
    const page = new DOMParser().parseFromString(html, "text/html");
    const style = page.querySelector("style");
    if (!style || !page.body.children.length) throw new Error("Mẫu phiếu lương không hợp lệ.");
    document.head.querySelector("style")?.remove();
    document.head.append(style);
    document.body.replaceChildren(...Array.from(page.body.childNodes));
    await Promise.all(Array.from(document.images, image => image.decode()));
    await document.fonts.ready;
    void document.body.offsetHeight;
    await window.__TAURI__.core.invoke("page_ready", { nonce, error: null });
  } catch (err) {
    await window.__TAURI__.core.invoke("page_ready", { nonce, error: String(err) });
  }
};
