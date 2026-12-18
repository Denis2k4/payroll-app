use std::{fs, path::Path};

fn main() {
    fs::create_dir_all("ui/template").unwrap();
    for file in [
        "styles.css",
        "renderer.js",
        "template/Logo_PHG_1.png",
        "lib/portalUploader.js",
        "bridge.js",
        "print.html",
        "print.js",
    ] {
        let source = if matches!(file, "bridge.js" | "print.html" | "print.js") {
            Path::new(file).to_owned()
        } else {
            Path::new("..").join(file)
        };
        println!("cargo:rerun-if-changed={}", source.display());
        fs::copy(
            source,
            Path::new("ui").join(file.trim_start_matches("lib/")),
        )
        .unwrap();
    }
    println!("cargo:rerun-if-changed=../index.html");
    let source = fs::read_to_string("../index.html").unwrap();
    let start = source.find("<link rel=\"preconnect\"").unwrap();
    let end = source
        .find("<link rel=\"stylesheet\" href=\"styles.css\"")
        .unwrap();
    let mut html = source;
    // Standalone build uses system fonts so startup and printing work offline.
    html.replace_range(start..end, "");
    let html=html.replace("script-src 'self';", "script-src 'self'; connect-src 'self' ipc: http://ipc.localhost;")
        .replace("<script src=\"renderer.js\"></script>", "<script src=\"portalUploader.js\"></script>\n  <script src=\"bridge.js\"></script>\n  <script src=\"renderer.js\"></script>")
        .replace("id=\"textCheckUpdate\">Cập nhật","id=\"textCheckUpdate\">Bản phát hành");
    #[cfg(feature="smoke-test")]
    {
        println!("cargo:rerun-if-changed=../scripts/smoke.js");
        let tests=fs::read_to_string("../scripts/smoke.js").unwrap();
        let renderer=fs::read_to_string("ui/renderer.js").unwrap();
        fs::write("ui/renderer.js",format!("{renderer}\n;{tests}")).unwrap();
    }
    fs::write("ui/index.html", html).unwrap();
    tauri_build::build()
}
