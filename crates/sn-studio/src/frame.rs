//! One frame of the editor window, shared by the eframe app and the headless screenshot.

use crate::actions::shortcut;
use crate::chrome::{menu_bar, ribbon, top_row};
use crate::config::{rgb, theme};
use crate::dock::{Tab, Viewer};
use crate::session::Tab as SessionTab;
use crate::state::StudioState;
use crate::{appearance, dialogs};
use egui::{Frame, Margin, RichText};
use egui_dock::DockArea;

fn margin(m: [f32; 2]) -> Margin {
    Margin::symmetric(m[0], m[1])
}

pub fn draw(st: &mut StudioState, ctx: &egui::Context) {
    let (c, m) = (&theme().colors, &theme().metrics);
    st.core.session.tick(ctx.input(|i| i.stable_dt) as f64);
    st.core.session.prune();
    if st.core.session.is_playing() {
        ctx.request_repaint();
    }
    if (ctx.zoom_factor() - st.core.zoom).abs() > 1e-3 {
        ctx.set_zoom_factor(st.core.zoom);
    }

    let mut actions = shortcut::pressed(ctx);
    egui::TopBottomPanel::top("menubar")
        .frame(
            Frame::none()
                .fill(rgb(c.menu_bar))
                .inner_margin(Margin::symmetric(4.0, 2.0)),
        )
        .show(ctx, |ui| menu_bar::show(ui, st, &mut actions));
    egui::TopBottomPanel::top("testbar")
        .frame(
            Frame::none()
                .fill(rgb(c.panel))
                .inner_margin(margin(m.top_row_margin)),
        )
        .show(ctx, |ui| top_row::show(ui, st, &mut actions));
    egui::TopBottomPanel::top("ribbon")
        .frame(
            Frame::none()
                .fill(rgb(c.panel))
                .inner_margin(margin(m.ribbon_margin)),
        )
        .show(ctx, |ui| ribbon::show(ui, st, &mut actions));
    egui::TopBottomPanel::bottom("status")
        .frame(
            Frame::none()
                .fill(rgb(c.panel_dark))
                .inner_margin(margin(m.status_margin)),
        )
        .show(ctx, |ui| status_bar(ui, st));

    let style = appearance::dock_style(&ctx.style());
    let StudioState { dock, core } = st;
    egui::CentralPanel::default()
        .frame(Frame::none().fill(rgb(c.bg)))
        .show(ctx, |ui| {
            DockArea::new(dock)
                .style(style)
                .show_inside(ui, &mut Viewer { core });
        });

    for action in actions {
        st.run_action(&action);
    }
    sync_script_tabs(st);
    dialogs::show(ctx, &mut st.core);
    if st.core.quit {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn sync_script_tabs(st: &mut StudioState) {
    for id in st.core.session.open_scripts.clone() {
        let tab = Tab::Script(id);
        if st.dock.find_tab(&tab).is_none() {
            st.dock.main_surface_mut().push_to_first_leaf(tab.clone());
        }
        if st.core.session.tab == SessionTab::Script(id) {
            if let Some(loc) = st.dock.find_tab(&tab) {
                st.dock.set_active_tab(loc);
            }
            st.core.session.tab = SessionTab::Viewport;
        }
    }
}

fn status_bar(ui: &mut egui::Ui, st: &StudioState) {
    let c = &theme().colors;
    let s = &st.core.session;
    let mode = if s.is_playing() { "Playing" } else { "Editing" };
    ui.horizontal(|ui| {
        ui.label(RichText::new(mode).strong());
        ui.separator();
        ui.label(format!("{} selected", s.selection.len()));
        ui.separator();
        ui.label(format!("{} instances", s.dm.borrow().len()));
        ui.separator();
        let fps = 1.0 / ui.ctx().input(|i| i.stable_dt).max(1e-4);
        ui.label(RichText::new(format!("{fps:.0} fps")).color(rgb(c.text_dim)));
    });
}
