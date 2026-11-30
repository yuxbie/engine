use crate::session::EditorSession;
use std::path::Path;

/// File > Export: next to the place, `exports/<name><exe suffix>` = this executable + embedded place.
pub fn export_game(s: &mut EditorSession) {
    let Some(place) = s.path.clone() else {
        s.error("Save the place before exporting.");
        return;
    };
    s.save_to(place.clone());
    let Ok(player) = std::env::current_exe() else {
        s.error("Cannot locate the running executable.");
        return;
    };
    let out_dir = place.parent().unwrap_or(Path::new(".")).join("exports");
    let stem = place
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "game".into());
    let out = out_dir.join(format!("{stem}{}", std::env::consts::EXE_SUFFIX));
    let result = sn_project::place::to_json(&s.dm.borrow())
        .map_err(|e| e.to_string())
        .and_then(|json| {
            std::fs::create_dir_all(&out_dir)
                .map_err(|e| e.to_string())
                .map(|_| json)
        })
        .and_then(|json| {
            sn_project::pack::build_executable(&player, json.as_bytes(), &out)
                .map_err(|e| e.to_string())
        });
    match result {
        Ok(()) => s.info(format!("Exported standalone game: {}", out.display())),
        Err(e) => s.error(format!("Export failed: {e}")),
    }
}
