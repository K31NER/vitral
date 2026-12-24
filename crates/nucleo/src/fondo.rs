use serde_json::Value;

/// Ruta del fondo que Wallpaper Engine muestra en el monitor principal, según su `config.json`.
pub fn fondo_activo(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    v.as_object()?.values().find_map(|usuario| {
        usuario
            .pointer("/general/wallpaperconfig/selectedwallpapers/Monitor0/file")?
            .as_str()
            .filter(|s| !s.is_empty())
            .map(Into::into)
    })
}
