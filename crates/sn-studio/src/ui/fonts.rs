use egui::{FontData, FontDefinitions, FontFamily};

pub const OUTLINE_FAMILY: &str = "tabler";
pub const FILLED_FAMILY: &str = "tabler-filled";

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let faces: [(&str, &[u8]); 3] = [
        ("inter", include_bytes!("../../../../data/fonts/Inter.ttf")),
        (
            OUTLINE_FAMILY,
            include_bytes!("../../../../data/icons/tabler/tabler-icons.ttf"),
        ),
        (
            FILLED_FAMILY,
            include_bytes!("../../../../data/icons/tabler/tabler-icons-filled.ttf"),
        ),
    ];
    for (name, bytes) in faces {
        fonts
            .font_data
            .insert(name.to_owned(), FontData::from_static(bytes));
    }
    if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
        list.insert(0, "inter".to_owned());
    }
    for family in [OUTLINE_FAMILY, FILLED_FAMILY] {
        fonts
            .families
            .insert(FontFamily::Name(family.into()), vec![family.to_owned()]);
    }
    ctx.set_fonts(fonts);
}
