//! Salvar arquivos escolhidos pela pessoa (exportações e backup).

use crate::App;

/// Pergunta onde salvar. `None`: a pessoa cancelou.
#[cfg(windows)]
fn ask(name: &str, kind: &str, extension: &str) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().add_filter(kind, &[extension]).set_file_name(name).save_file()
}

/// Fora do Windows (só o modo de capturas) não há janela para perguntar.
#[cfg(not(windows))]
fn ask(_: &str, _: &str, _: &str) -> Option<std::path::PathBuf> {
    None
}

impl App {
    pub(crate) fn export(&mut self, ctx: &egui::Context, name: &str, kind: &str, extension: &str, bytes: &[u8]) {
        let Some(path) = ask(name, kind, extension) else { return };
        match std::fs::write(&path, bytes) {
            Ok(()) => self.notify(ctx, format!("Salvo em {}", path.display()), false),
            Err(e) => self.fail(ctx, format!("Não foi possível salvar: {e}. O arquivo está aberto em outro programa?")),
        }
    }

    pub(crate) fn backup(&mut self, ctx: &egui::Context) {
        let name = format!("financeflow-backup-{}.db", self.today.format("%Y-%m-%d"));
        let Some(path) = ask(&name, "Banco de dados", "db") else { return };
        if path == App::data_folder().join("financeflow.db") {
            return self.fail(ctx, "Escolha outro arquivo: esse é o próprio banco em uso.");
        }
        match self.db.backup(&path) {
            Ok(()) => self.notify(ctx, format!("Cópia salva em {}", path.display()), false),
            Err(e) => self.fail(ctx, e.to_string()),
        }
    }
}
