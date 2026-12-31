use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
struct Profile {
    name: String,
    version: String,
    loader: String,
    ram: u32,
}

impl Default for Profile {
    fn default() -> Self {
        Self { name: "Default profile".into(), version: "1.21.4".into(), loader: "Fabric".into(), ram: 6 }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct NexusApp {
    page: String,
    profiles: Vec<Profile>,
    selected: usize,
    close_on_launch: bool,
    jvm_flags: bool,
    updates: bool,
    sodium: bool,
    lithium: bool,
    ferrite: bool,
    modernfix: bool,
    immediatelyfast: bool,
    entity_culling: bool,
    vsync: bool,
    fullscreen: bool,
    min_ram: u32,
    java_path: String,
    jvm_args: String,
    status: String,
    new_profile_name: String,
    show_new_profile: bool,
}

impl Default for NexusApp {
    fn default() -> Self {
        Self {
            page: "Home".into(),
            profiles: vec![Profile::default()],
            selected: 0,
            close_on_launch: true,
            jvm_flags: true,
            updates: true,
            sodium: true,
            lithium: true,
            ferrite: true,
            modernfix: true,
            immediatelyfast: true,
            entity_culling: true,
            vsync: false,
            fullscreen: false,
            min_ram: 2,
            java_path: "Use bundled / detected Java".into(),
            jvm_args: "-XX:+UseG1GC -XX:+UnlockExperimentalVMOptions".into(),
            status: "Launcher ready · Minecraft launching is not connected yet".into(),
            new_profile_name: "New profile".into(),
            show_new_profile: false,
        }
    }
}

impl NexusApp {
    fn selected_profile(&self) -> &Profile {
        &self.profiles[self.selected.min(self.profiles.len().saturating_sub(1))]
    }

    fn selected_profile_mut(&mut self) -> &mut Profile {
        let idx = self.selected.min(self.profiles.len().saturating_sub(1));
        &mut self.profiles[idx]
    }

    fn topbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("N").size(23.0).strong().color(egui::Color32::from_rgb(126, 224, 190)));
            ui.label(egui::RichText::new("NEXUS").size(19.0).strong().color(egui::Color32::WHITE));
            ui.add_space(28.0);
            for p in ["Home", "Instances", "Performance", "Mods", "Settings"] {
                let active = self.page == p;
                let button = egui::Button::new(egui::RichText::new(p).color(if active { egui::Color32::WHITE } else { egui::Color32::from_rgb(145, 155, 153) }).strong())
                    .fill(if active { egui::Color32::from_rgb(48, 62, 59) } else { egui::Color32::TRANSPARENT })
                    .corner_radius(7.0);
                if ui.add(button).clicked() { self.page = p.into(); }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("●  LAUNCHER READY").size(11.0).color(egui::Color32::from_rgb(126, 224, 190)));
                ui.label(egui::RichText::new("NX").strong().color(egui::Color32::WHITE).background_color(egui::Color32::from_rgb(47, 62, 59)));
            });
        });
    }

    fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.add_space(16.0);
        ui.label(egui::RichText::new("YOUR MINECRAFT WORKSPACE").size(10.0).strong().color(egui::Color32::from_rgb(126, 224, 190)));
        ui.heading(egui::RichText::new(title).size(29.0).strong().color(egui::Color32::WHITE));
        ui.label(egui::RichText::new(subtitle).color(egui::Color32::from_rgb(155, 164, 162)));
        ui.add_space(16.0);
    }

    fn card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgb(27, 32, 31))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(48, 57, 54)))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::same(16))
            .show(ui, add_contents).inner
    }

    fn toggle(ui: &mut egui::Ui, label: &str, value: &mut bool) {
        ui.horizontal(|ui| {
            ui.checkbox(value, "");
            ui.label(egui::RichText::new(label).color(egui::Color32::from_rgb(225, 231, 228)));
        });
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Welcome back.", "Everything you need to get into the game.");
        let p = self.selected_profile().clone();
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(&p.name).size(19.0).strong().color(egui::Color32::WHITE));
                    ui.label(egui::RichText::new(format!("Minecraft {} · {}", p.version, p.loader)).color(egui::Color32::from_rgb(153, 164, 160)));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_sized([118.0, 42.0], egui::Button::new(egui::RichText::new("PLAY  ↗").size(15.0).strong().color(egui::Color32::from_rgb(15, 25, 22))).fill(egui::Color32::from_rgb(126, 224, 190)).corner_radius(8.0)).clicked() {
                        self.status = "Preview build: Minecraft launching is not connected.".into();
                    }
                });
            });
        });
        ui.add_space(14.0);
        ui.columns(2, |cols| {
            Self::card(&mut cols[0], |ui| {
                ui.label(egui::RichText::new("SELECTED PROFILE").strong().color(egui::Color32::from_rgb(126, 224, 190)));
                ui.add_space(10.0);
                ui.label(egui::RichText::new(&p.name).size(17.0).strong().color(egui::Color32::WHITE));
                ui.label(format!("{} · Minecraft {}", p.loader, p.version));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| { ui.label(egui::RichText::new(&p.version).strong().color(egui::Color32::WHITE)); ui.label("GAME VERSION"); });
                    ui.add_space(20.0);
                    ui.vertical(|ui| { ui.label(egui::RichText::new(&p.loader).strong().color(egui::Color32::WHITE)); ui.label("LOADER"); });
                    ui.add_space(20.0);
                    ui.vertical(|ui| { ui.label(egui::RichText::new(format!("{} GB", p.ram)).strong().color(egui::Color32::WHITE)); ui.label("RAM"); });
                });
                if ui.button("Manage profiles  ↗").clicked() { self.page = "Instances".into(); }
            });
            Self::card(&mut cols[1], |ui| {
                ui.label(egui::RichText::new("QUICK SETTINGS").strong().color(egui::Color32::from_rgb(126, 224, 190)));
                Self::toggle(ui, "Close launcher on game start", &mut self.close_on_launch);
                Self::toggle(ui, "Recommended JVM flags", &mut self.jvm_flags);
                Self::toggle(ui, "Check for updates", &mut self.updates);
                if ui.button("Configure performance  ↗").clicked() { self.page = "Performance".into(); }
            });
        });
    }

    fn instances(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Instances", "Manage separate game configurations.");
        if ui.button("+  Create profile").clicked() { self.show_new_profile = true; }
        if self.show_new_profile {
            Self::card(ui, |ui| {
                ui.label("Profile name");
                ui.text_edit_singleline(&mut self.new_profile_name);
                ui.horizontal(|ui| {
                    if ui.button("Create").clicked() {
                        let mut p = Profile::default();
                        p.name = if self.new_profile_name.trim().is_empty() { "New profile".into() } else { self.new_profile_name.trim().into() };
                        self.profiles.push(p);
                        self.selected = self.profiles.len() - 1;
                        self.show_new_profile = false;
                    }
                    if ui.button("Cancel").clicked() { self.show_new_profile = false; }
                });
            });
        }
        let mut remove: Option<usize> = None;
        for i in 0..self.profiles.len() {
            Self::card(ui, |ui| {
                ui.horizontal(|ui| {
                    let selected = self.selected == i;
                    if ui.selectable_label(selected, format!("▦  {}", self.profiles[i].name)).clicked() { self.selected = i; }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.profiles.len() > 1 && ui.small_button("Delete").clicked() { remove = Some(i); }
                    });
                });
                if self.selected == i {
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Name"); ui.text_edit_singleline(&mut self.profiles[i].name);
                        ui.label("Version"); ui.text_edit_singleline(&mut self.profiles[i].version);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Loader");
                        egui::ComboBox::from_id_salt(("loader", i)).selected_text(&self.profiles[i].loader).show_ui(ui, |ui| {
                            for l in ["Fabric", "Quilt", "Forge", "NeoForge", "Vanilla"] { ui.selectable_value(&mut self.profiles[i].loader, l.into(), l); }
                        });
                        ui.label("RAM");
                        ui.add(egui::Slider::new(&mut self.profiles[i].ram, 2..=16).suffix(" GB"));
                    });
                }
            });
            ui.add_space(8.0);
        }
        if let Some(i) = remove { self.profiles.remove(i); self.selected = self.selected.min(self.profiles.len()-1); }
    }

    fn performance(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Performance", "Tune your client configuration.");
        Self::card(ui, |ui| {
            ui.label(egui::RichText::new("MEMORY ALLOCATION").strong().color(egui::Color32::from_rgb(126, 224, 190)));
            ui.add(egui::Slider::new(&mut self.selected_profile_mut().ram, 2..=16).suffix(" GB"));
            ui.horizontal(|ui| {
                ui.label("Minimum RAM");
                ui.add(egui::Slider::new(&mut self.min_ram, 1..=8).suffix(" GB"));
            });
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            ui.label(egui::RichText::new("DISPLAY").strong().color(egui::Color32::from_rgb(126, 224, 190)));
            Self::toggle(ui, "VSync", &mut self.vsync);
            Self::toggle(ui, "Fullscreen", &mut self.fullscreen);
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            ui.label(egui::RichText::new("JAVA & JVM").strong().color(egui::Color32::from_rgb(126, 224, 190)));
            ui.label("Java runtime");
            ui.text_edit_singleline(&mut self.java_path);
            ui.label("Additional JVM arguments");
            ui.text_edit_multiline(&mut self.jvm_args);
            Self::toggle(ui, "Enable recommended JVM flags", &mut self.jvm_flags);
        });
    }

    fn mods(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Mods", "Performance mod preferences for this profile.");
        Self::card(ui, |ui| {
            ui.label(egui::RichText::new("PERFORMANCE").strong().color(egui::Color32::from_rgb(126, 224, 190)));
            Self::toggle(ui, "Sodium — rendering optimisation", &mut self.sodium);
            Self::toggle(ui, "Lithium — game logic optimisation", &mut self.lithium);
            Self::toggle(ui, "FerriteCore — memory optimisation", &mut self.ferrite);
            Self::toggle(ui, "ModernFix — performance and fixes", &mut self.modernfix);
            Self::toggle(ui, "ImmediatelyFast — immediate-mode rendering", &mut self.immediatelyfast);
            Self::toggle(ui, "Entity Culling — skip hidden entities", &mut self.entity_culling);
        });
        ui.add_space(10.0);
        ui.label(egui::RichText::new("These are saved UI preferences only. Mod downloads and installation are not implemented in this preview.").color(egui::Color32::from_rgb(153, 164, 160)));
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Settings", "Launcher preferences.");
        Self::card(ui, |ui| {
            Self::toggle(ui, "Minimise to tray (planned)", &mut self.close_on_launch);
            Self::toggle(ui, "Check for updates", &mut self.updates);
            ui.separator();
            ui.label("Language");
            egui::ComboBox::from_id_salt("language").selected_text("English").show_ui(ui, |ui| { ui.label("English"); ui.label("Русский (planned)"); });
            ui.label("Minecraft directory");
            ui.add_enabled(false, egui::TextEdit::singleline(&mut "Default user directory".to_owned()));
        });
        ui.add_space(10.0);
        ui.label(egui::RichText::new("NEXUS Client 0.4.0 · Rust + egui").color(egui::Color32::from_rgb(126, 224, 190)));
    }
}

impl eframe::App for NexusApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        let mut style = (*ctx.style()).clone();
        style.visuals.panel_fill = egui::Color32::from_rgb(17, 21, 20);
        style.visuals.window_fill = egui::Color32::from_rgb(27, 32, 31);
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(39, 47, 44);
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(55, 68, 63);
        style.spacing.item_spacing = egui::vec2(9.0, 9.0);
        ctx.set_style(style);

        egui::TopBottomPanel::top("topbar").frame(egui::Frame::new().fill(egui::Color32::from_rgb(20, 25, 23)).inner_margin(egui::Margin::symmetric(18, 12))).show(ctx, |ui| self.topbar(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(17, 21, 20)).inner_margin(egui::Margin::symmetric(28, 18))).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.page.as_str() {
                    "Home" => self.home(ui),
                    "Instances" => self.instances(ui),
                    "Performance" => self.performance(ui),
                    "Mods" => self.mods(ui),
                    "Settings" => self.settings(ui),
                    _ => self.home(ui),
                }
            });
        });
        egui::TopBottomPanel::bottom("status").frame(egui::Frame::new().fill(egui::Color32::from_rgb(20, 25, 23)).inner_margin(egui::Margin::symmetric(18, 7))).show(ctx, |ui| {
            ui.label(egui::RichText::new(&self.status).size(11.0).color(egui::Color32::from_rgb(145, 160, 153)));
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("NEXUS Client")
            .with_inner_size([1180.0, 790.0])
            .with_min_inner_size([850.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "NEXUS Client",
        options,
        Box::new(|cc| {
            let app = cc.storage.and_then(|s| eframe::get_value::<NexusApp>(s, eframe::APP_KEY)).unwrap_or_default();
            Ok(Box::new(app))
        }),
    )
}
