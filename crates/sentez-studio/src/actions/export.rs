use crate::app::StudioApp;

impl StudioApp {
    /// File > Export: `exports/<name><exe suffix>` next to the place = this executable + embedded place.
    pub fn export(&mut self) {
        let s = &mut self.session;
        let Some(place) = s.path.clone() else {
            s.error("Save the place before exporting.");
            return;
        };
        s.save_to(place.clone());
        let Some(player) = std::env::current_exe().ok() else {
            s.error("Cannot locate the running executable.");
            return;
        };
        let out_dir = place
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join("exports");
        let stem = place
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "game".into());
        let out = out_dir.join(format!("{stem}{}", std::env::consts::EXE_SUFFIX));
        let result = sentez_project::place::to_json(&s.dm.borrow())
            .map_err(|e| e.to_string())
            .and_then(|json| {
                std::fs::create_dir_all(&out_dir)
                    .map_err(|e| e.to_string())
                    .map(|_| json)
            })
            .and_then(|json| {
                sentez_project::pack::build_executable(&player, json.as_bytes(), &out)
                    .map_err(|e| e.to_string())
            });
        match result {
            Ok(()) => s.info(format!("Exported standalone game: {}", out.display())),
            Err(e) => s.error(format!("Export failed: {e}")),
        }
    }
}
