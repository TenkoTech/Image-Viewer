//! The native image control owns decoding, zoom, pan and full-screen viewing.
//! Only presentation requests and the resulting scale cross this boundary.
use tenko_data_viewer::{event_key, json, option, Ui, Value, Viewer};

tenko_data_viewer::export_viewer!(Image);

#[derive(Default)]
struct Image {
    height: usize,
    percent: f64,
    request: Option<(f64, u32)>,
    fullscreen: u32,
}

impl Image {
    fn scale(&mut self, percent: f64) {
        let key = self.request.map_or(1, |(_, key)| (key + 1) % 1_000_000_000);
        self.percent = percent.clamp(0., 6400.);
        self.request = Some((self.percent, key));
    }
}

impl Viewer for Image {
    const MAX_TEXT_BYTES: usize = 0;

    fn defaults(&mut self, settings: &Value) {
        self.height = match settings["preview-height"].as_str() {
            Some("compact") => 1, Some("large") => 2, Some("tall") => 3, _ => 0,
        };
    }

    fn load(&mut self, _: &str, _: String) -> Result<(), String> {
        self.fullscreen = 0;
        self.scale(self.percent);
        Ok(())
    }

    fn draw(&mut self, ui: &mut Ui) {
        ui.button("toolbar", "fit", "Fit", false);
        ui.button("toolbar", "actual", "100%", false);
        ui.button("toolbar", "smaller", "Zoom out", self.percent > 0. && self.percent <= 1.);
        ui.button("toolbar", "larger", "Zoom in", self.percent >= 6400.);
        ui.button("toolbar", "fullscreen", "Full screen", false);
        ui.choices("toolbar", "size", "Preview height", &self.height.to_string(), vec![
            option("0","Medium"), option("1","Compact"), option("2","Large"), option("3","Tall")
        ]);
        let scale = if self.percent == 0. { "Fit".to_owned() } else { format!("{:.1}%", self.percent) };
        ui.caption("scale",format!("{scale} · Wheel to zoom · Middle-drag to pan · F to fit"));
        let mut props = json!({"grant":"source", "path":ui.path, "revision":ui.revision, "action":"image",
            "alt":ui.path.rsplit('/').next().unwrap_or("Image"), "fit":"contain", "navigate":true,
            "height":([440,256,680,960][self.height])});
        if let Some((percent, key)) = self.request { props["zoom"] = json!({"key":key, "percent":percent}); }
        if self.fullscreen > 0 { props["openRequest"] = json!(format!("{}-{}",ui.revision,self.fullscreen)); }
        ui.push("image", "root", "image", props);
    }

    fn event(&mut self, event: &Value) -> bool {
        let scale = if self.percent == 0. { 100. } else { self.percent };
        match event_key(event) {
            ("activate", "fit") => self.scale(0.),
            ("activate", "actual") => self.scale(100.),
            ("activate", "smaller") => self.scale((scale / 1.5).max(1.)),
            ("activate", "larger") => self.scale(scale * 1.5),
            ("activate", "fullscreen") => self.fullscreen = self.fullscreen.wrapping_add(1).max(1),
            ("change","size") => {
                let Some(height) = event["value"].as_str().and_then(|s| s.parse::<usize>().ok())
                    .filter(|&h| h < 4) else { return false };
                self.height = height;
            }
            ("zoom","image") => {
                let Some(percent) = event["percent"].as_f64().filter(|v| (0.0..=100_000.0).contains(v)) else { return false };
                if (self.percent - percent).abs() < 0.01 { return false; }
                self.percent = percent;
            }
            _ => return false,
        }
        true
    }

    fn save(&self) -> Value { json!({"height":self.height}) }
    fn restore(&mut self, state: &Value) {
        self.height = state["height"].as_u64().filter(|&h| h < 4).unwrap_or(0) as usize;
    }
}
