use std::path::PathBuf;

fn windows_fonts() -> PathBuf {
    std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows")).join("Fonts")
}

fn first_file(names: &[&str]) -> Option<Vec<u8>> {
    let dirs = [windows_fonts(), PathBuf::from("/usr/share/fonts/truetype/dejavu")];
    for d in dirs {
        for n in names {
            if let Ok(b) = std::fs::read(d.join(n)) {
                return Some(b);
            }
        }
    }
    None
}

pub fn regular() -> Option<Vec<u8>> {
    first_file(&["consola.ttf", "DejaVuSansMono.ttf"])
}

pub fn bold() -> Option<Vec<u8>> {
    first_file(&["consolab.ttf", "DejaVuSansMono-Bold.ttf"])
}

pub fn fallback() -> Vec<u8> {
    let defs = eframe::egui::FontDefinitions::default();
    let mono = defs.families.get(&eframe::egui::FontFamily::Monospace).and_then(|f| f.first().cloned()).unwrap_or_default();
    defs.font_data.get(&mono).map(|f| f.font.as_ref().as_ref().to_vec()).unwrap_or_default()
}
