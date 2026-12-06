//! Toxic Biohazard panel (type 53): authentic dark-green biohazard styling, preset selector,
//! 6-operator FM controls, 6x6 FM matrix, filter, 2 LFOs and FX.

use eframe::egui::{self, Color32, RichText, Sense, Vec2};
use honeydew_audio::biohazard::PRESET_NAMES;

use crate::params::param_name;

use super::super::controls::{knob, labelled_knob};
use super::super::layout::{self, Palette, Section, Title, panel_header, section};
use super::super::{Host, Panel};

const BIO_BG: Color32 = Color32::from_rgb(18, 26, 22);
const BIO_PANEL: Color32 = Color32::from_rgb(24, 36, 30);
const BIO_BORDER: Color32 = Color32::from_rgb(56, 98, 66);
const BIO_GREEN: Color32 = Color32::from_rgb(118, 255, 92);
const BIO_AMBER: Color32 = Color32::from_rgb(245, 195, 66);
const BIO_DIM: Color32 = Color32::from_rgb(138, 168, 146);

const TABS: [&str; 6] = ["MAIN", "OSC 1-3", "OSC 4-6", "FM MTX", "FILTER", "LFO/FX"];
const WAVES: [&str; 8] = ["SIN", "TRI", "SAW", "SQR", "PLS", "HLF", "ORG", "NSE"];
const RATIOS_TXT: [&str; 13] = [
    "0.5", "1.0", "2.0", "3.0", "4.0", "5.0", "6.0", "7.0", "8.0", "9.0", "10", "12", "16",
];

fn palette() -> Palette {
    Palette {
        bg: BIO_BG,
        panel: BIO_PANEL,
        border: BIO_BORDER,
        accent: BIO_GREEN,
        text: Color32::from_rgb(225, 242, 228),
        dim: BIO_DIM,
    }
}

pub(super) fn draw(ui: &mut egui::Ui, panel: &Panel, host: &mut Host<'_>) {
    let pal = palette();
    let base = panel.instance_id;
    let tab_id = ui.id().with(("bio_tab", base));
    let mut tab = ui.data(|d| d.get_temp::<usize>(tab_id)).unwrap_or(0);

    egui::Frame::NONE
        .fill(BIO_BG)
        .stroke(egui::Stroke::new(1.0, BIO_BORDER))
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            panel_header(
                ui,
                panel,
                host,
                pal,
                Title::Name("TOXIC BIOHAZARD"),

                |ui| {
                    preset_bar(ui, panel, host);
                },
            );

            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (i, label) in TABS.iter().enumerate() {
                    let active = tab == i;
                    let fill = if active {
                        Color32::from_rgb(42, 82, 52)
                    } else {
                        Color32::from_rgb(22, 32, 26)
                    };
                    let txt = if active { BIO_GREEN } else { BIO_DIM };
                    let btn = egui::Button::new(RichText::new(*label).size(11.5).strong().color(txt))
                        .fill(fill)
                        .stroke(egui::Stroke::new(
                            1.0,
                            if active { BIO_GREEN } else { BIO_BORDER },
                        ));
                    if ui.add(btn).clicked() {
                        tab = i;
                    }
                }
            });
            ui.data_mut(|d| d.insert_temp(tab_id, tab));
            ui.add_space(6.0);

            match tab {
                0 => draw_main(ui, panel, host, pal),
                1 => draw_ops(ui, panel, host, pal, 0..3),
                2 => draw_ops(ui, panel, host, pal, 3..6),
                3 => draw_fm_matrix(ui, panel, host, pal),
                4 => draw_filter(ui, panel, host, pal),
                _ => draw_lfo_fx(ui, panel, host, pal),
            }
        });
}

fn preset_bar(ui: &mut egui::Ui, panel: &Panel, host: &mut Host<'_>) {
    let max_idx = PRESET_NAMES.len().saturating_sub(1);
    let cur_val = panel.param(1);
    let mut idx = (cur_val * max_idx as f32).round() as usize;
    idx = idx.min(max_idx);

    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(RichText::new(" < ").strong().color(BIO_GREEN))
                    .fill(Color32::from_rgb(20, 34, 24)),
            )
            .clicked()
        {
            let next = if idx == 0 { max_idx } else { idx - 1 };
            host.set_param(panel.instance_id, 1, next as f32 / max_idx as f32);
        }

        let name = format!("{:02}: {}", idx + 1, PRESET_NAMES[idx]);
        egui::Frame::NONE
            .fill(Color32::from_rgb(12, 20, 15))
            .stroke(egui::Stroke::new(1.0, BIO_BORDER))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(name)
                        .monospace()
                        .size(12.0)
                        .strong()
                        .color(BIO_GREEN),
                );
            });

        if ui
            .add(
                egui::Button::new(RichText::new(" > ").strong().color(BIO_GREEN))
                    .fill(Color32::from_rgb(20, 34, 24)),
            )
            .clicked()
        {
            let next = if idx >= max_idx { 0 } else { idx + 1 };
            host.set_param(panel.instance_id, 1, next as f32 / max_idx as f32);
        }
    });
}
fn draw_main(ui: &mut egui::Ui, panel: &Panel, host: &mut Host<'_>, pal: Palette) {
    ui.horizontal_wrapped(|ui| {
        section(ui, pal, Section { title: "MASTER & DRIVE", width: 250.0 }, |ui| {
            ui.horizontal(|ui| {
                for idx in [2usize, 3, 10, 9] {
                    labelled_knob(ui, panel, host, idx, pal, param_name(53, idx));
                }
            });
        });

        section(ui, pal, Section { title: "UNISON & GLIDE", width: 250.0 }, |ui| {
            ui.horizontal(|ui| {
                for idx in [4usize, 5, 6, 7] {
                    labelled_knob(ui, panel, host, idx, pal, param_name(53, idx));
                }
            });
            ui.add_space(4.0);
            let mono = panel.param(8) > 0.5;
            if ui
                .selectable_label(
                    mono,
                    RichText::new(if mono { "MODE: MONO / LEGATO" } else { "MODE: POLY (8 VOICES)" })
                        .color(BIO_AMBER)
                        .strong(),
                )
                .clicked()
            {
                host.set_param(panel.instance_id, 8, if mono { 0.0 } else { 1.0 });
            }
        });

        section(ui, pal, Section { title: "QUICK MACRO", width: 250.0 }, |ui| {
            ui.horizontal(|ui| {
                for (idx, lbl) in [(12, "CUTOFF"), (13, "RESO"), (77, "FM 2->1"), (34, "DELAY")] {
                    labelled_knob(ui, panel, host, idx, pal, lbl);
                }
            });
        });
    });
}

fn draw_ops(
    ui: &mut egui::Ui,
    panel: &Panel,
    host: &mut Host<'_>,
    pal: Palette,
    range: std::ops::Range<usize>,
) {
    ui.horizontal_wrapped(|ui| {
        for k in range {
            let b = 35 + k * 7;
            let title = format!("OPERATOR {}", k + 1);
            section(ui, pal, Section { title: &title, width: 265.0 }, |ui| {
                ui.horizontal(|ui| {
                    let w_idx = ((panel.param(b) * 7.0).round() as usize).min(7);
                    if ui
                        .button(RichText::new(format!("WAVE: {}", WAVES[w_idx])).color(BIO_AMBER))
                        .clicked()
                    {
                        let next = (w_idx + 1) % 8;
                        host.set_param(panel.instance_id, b, next as f32 / 7.0);
                    }
                    let r_idx = ((panel.param(b + 1) * 12.0).round() as usize).min(12);
                    if ui
                        .button(RichText::new(format!("RATIO: {}x", RATIOS_TXT[r_idx])).color(BIO_GREEN))
                        .clicked()
                    {
                        let next = (r_idx + 1) % 13;
                        host.set_param(panel.instance_id, b + 1, next as f32 / 12.0);
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for (off, lbl) in [(2, "FINE"), (3, "LEVEL"), (4, "ATK"), (5, "DEC"), (6, "REL")] {
                        labelled_knob(ui, panel, host, b + off, pal, lbl);
                    }
                });
            });
        }
    });
}

fn draw_fm_matrix(ui: &mut egui::Ui, panel: &Panel, host: &mut Host<'_>, pal: Palette) {
    section(ui, pal, Section { title: "FM MODULATION MATRIX (MODULATOR -> CARRIER)", width: 420.0 }, |ui| {
        let routes: [(usize, &str); 12] = [
            (77, "2 -> 1"),
            (80, "3 -> 1"),
            (82, "4 -> 1"),
            (84, "5 -> 1"),
            (86, "6 -> 1"),
            (87, "1 -> 1 FB"),
            (79, "3 -> 2"),
            (78, "2 -> 2 FB"),
            (81, "4 -> 3"),
            (83, "5 -> 4"),
            (85, "6 -> 5"),
            (88, "6 -> 6 FB"),
        ];
        egui::Grid::new(("bio_fm_grid", panel.instance_id))
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                for (i, (idx, lbl)) in routes.iter().enumerate() {
                    labelled_knob(ui, panel, host, *idx, pal, lbl);
                    if (i + 1) % 6 == 0 {
                        ui.end_row();
                    }
                }
            });
    });
}

fn draw_filter(ui: &mut egui::Ui, panel: &Panel, host: &mut Host<'_>, pal: Palette) {
    ui.horizontal_wrapped(|ui| {
        section(ui, pal, Section { title: "MULTIMODE FILTER", width: 290.0 }, |ui| {
            let mode = ((panel.param(11) * 2.0).round() as usize).min(2);
            let mode_name = ["LOWPASS 24dB", "BANDPASS", "HIGHPASS"][mode];
            if ui
                .button(RichText::new(format!("FILTER TYPE: {mode_name}")).color(BIO_AMBER).strong())
                .clicked()
            {
                let next = (mode + 1) % 3;
                host.set_param(panel.instance_id, 11, next as f32 / 2.0);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for (idx, lbl) in [(12, "CUTOFF"), (13, "RESO"), (14, "ENV AMT"), (15, "KBD"), (16, "VEL")] {
                    labelled_knob(ui, panel, host, idx, pal, lbl);
                }
            });
        });

        section(ui, pal, Section { title: "FILTER ENVELOPE (ADSR)", width: 240.0 }, |ui| {
            ui.horizontal(|ui| {
                for (idx, lbl) in [(17, "ATK"), (18, "DEC"), (19, "SUS"), (20, "REL")] {
                    labelled_knob(ui, panel, host, idx, pal, lbl);
                }
            });
        });
    });
}

fn draw_lfo_fx(ui: &mut egui::Ui, panel: &Panel, host: &mut Host<'_>, pal: Palette) {
    ui.horizontal_wrapped(|ui| {
        section(ui, pal, Section { title: "LFO 1 & LFO 2", width: 260.0 }, |ui| {
            ui.horizontal(|ui| {
                for (idx, lbl) in [(22, "LFO1 SPD"), (23, "LFO1 AMT"), (26, "LFO2 SPD"), (27, "LFO2 AMT")] {
                    labelled_knob(ui, panel, host, idx, pal, lbl);
                }
            });
            ui.horizontal(|ui| {
                let d1 = ((panel.param(24) * 2.0).round() as usize).min(2);
                let d2 = ((panel.param(28) * 2.0).round() as usize).min(2);
                let dests = ["CUTOFF", "PITCH", "FM AMT"];
                if ui.button(RichText::new(format!("LFO1 -> {}", dests[d1])).color(BIO_GREEN)).clicked() {
                    host.set_param(panel.instance_id, 24, ((d1 + 1) % 3) as f32 / 2.0);
                }
                if ui.button(RichText::new(format!("LFO2 -> {}", dests[d2])).color(BIO_GREEN)).clicked() {
                    host.set_param(panel.instance_id, 28, ((d2 + 1) % 3) as f32 / 2.0);
                }
            });
        });

        section(ui, pal, Section { title: "CHORUS & STEREO DELAY", width: 310.0 }, |ui| {
            ui.horizontal(|ui| {
                for (idx, lbl) in [
                    (29, "CHR MIX"),
                    (30, "CHR SPD"),
                    (31, "DLY TIME"),
                    (32, "DLY FDBK"),
                    (33, "DLY TONE"),
                    (34, "DLY MIX"),
                ] {
                    labelled_knob(ui, panel, host, idx, pal, lbl);
                }
            });
        });
    });
}
