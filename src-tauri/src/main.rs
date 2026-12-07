fn main() {
    // Arch + Wayland/NVIDIA'da webkit2gtk beyaz ekran / çökme sorunlarına karşı
    #[cfg(target_os = "linux")]
    {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("uygulama başlatılamadı");
}
