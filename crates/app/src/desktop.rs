//! A janela no Windows.
//!
//! Tudo o que dá errado ao abrir vai para `financeflow.log`, na pasta dos dados, e para uma mensagem na tela: sem console,
//! um erro aqui faria o programa parecer que "não abre".

use crate::App;
use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
use eframe::wgpu;
use financeflow_core::db::{Db, data_dir};
use std::io::Write;
use std::sync::Arc;

fn log(message: &str) {
    let _ = std::fs::create_dir_all(data_dir());
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir().join("financeflow.log")) {
        let _ = writeln!(file, "{} {message}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}

struct Desktop {
    app: App,
    frames: u32,
}

impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frames = self.frames.saturating_add(1);
        // No segundo desenho o primeiro já chegou à tela.
        if self.frames == 2 {
            log("Janela desenhada.");
        }
        self.app.set_today(chrono::Local::now().date_naive());
        // Sem mexer no programa, ele ainda redesenha de vez em quando para a data virar.
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(60));
        self.app.ui(ui);
    }
}

fn error(message: String) {
    log(&message);
    let message = format!("{message}\n\nDetalhes em {}", data_dir().join("financeflow.log").display());
    rfd::MessageDialog::new().set_title("FinanceFlow").set_description(message).set_level(rfd::MessageLevel::Error).show();
}

/// Há uma placa de vídeo de verdade (não o desenho pelo processador) com DirectX 12.
fn has_dx12_card() -> bool {
    let instance = wgpu::Instance::default();
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::DX12));
    adapters.iter().any(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
}

/// DirectX 12; num PC sem placa dele, OpenGL ou o desenho pelo processador (máquinas virtuais, área de trabalho remota).
/// O Vulkan fica de fora: programas que se enfiam nele (gravadores, overlays) costumam derrubar a abertura.
fn graphics() -> WgpuSetup {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = if has_dx12_card() { wgpu::Backends::DX12 } else { wgpu::Backends::DX12 | wgpu::Backends::GL };
    setup.power_preference = wgpu::PowerPreference::None;
    setup.native_adapter_selector = Some(Arc::new(|adapters: &[wgpu::Adapter], surface: Option<&wgpu::Surface<'_>>| {
        let order = |adapter: &&wgpu::Adapter| {
            let info = adapter.get_info();
            (info.device_type == wgpu::DeviceType::Cpu, info.backend != wgpu::Backend::Dx12)
        };
        let chosen = adapters.iter().filter(|a| surface.is_none_or(|s| a.is_surface_supported(s))).min_by_key(order);
        let adapter = chosen.ok_or_else(|| "nenhuma placa de vídeo serve (atualize o driver de vídeo)".to_owned())?;
        let info = adapter.get_info();
        log(&format!("Placa: {} ({:?}, driver {})", info.name, info.backend, info.driver_info));
        Ok(adapter.clone())
    }));
    WgpuSetup::CreateNew(setup)
}

pub fn run() {
    std::panic::set_hook(Box::new(|panic| error(format!("O FinanceFlow parou por um erro.\n\n{panic}"))));
    log(&format!("Abrindo o FinanceFlow {}.", env!("CARGO_PKG_VERSION")));
    let db = match Db::open(&data_dir().join("financeflow.db")) {
        Ok(db) => db,
        Err(e) => return error(format!("Não foi possível abrir seus dados em {}.\n\n{e}", data_dir().display())),
    };
    log("Dados abertos.");
    let icon = image::load_from_memory(include_bytes!("../assets/icon.png")).ok().map(|i| {
        let i = i.to_rgba8();
        egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
    });
    let mut viewport =
        egui::ViewportBuilder::default().with_title("FinanceFlow").with_inner_size([1280.0, 820.0]).with_min_inner_size([1000.0, 660.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        wgpu_options: WgpuConfiguration { wgpu_setup: graphics(), ..Default::default() },
        ..Default::default()
    };
    let today = chrono::Local::now().date_naive();
    let result = eframe::run_native(
        "FinanceFlow",
        options,
        Box::new(move |cc| Ok(Box::new(Desktop { app: App::new(&cc.egui_ctx, db, today), frames: 0 }))),
    );
    if let Err(e) = result {
        error(format!("Não foi possível abrir a janela: {e}"));
    }
}
