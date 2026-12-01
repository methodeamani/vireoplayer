use crate::ai::providers::{SeparationResult, SeparationStem, SourceSeparationProvider};
use crate::error::{AppError, AppResult};
use std::path::Path;

/// Modèles Demucs disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemucsModel {
    Htdemucs,
    HdemucsHigh,
    Mdx,
    MdxQ,
}

impl DemucsModel {
    pub fn name(&self) -> &'static str {
        match self {
            DemucsModel::Htdemucs => "htdemucs",
            DemucsModel::HdemucsHigh => "htdemucs_ft",
            DemucsModel::Mdx => "mdx_extra",
            DemucsModel::MdxQ => "mdx_extra_q",
        }
    }

    pub fn stems(&self) -> &'static [&'static str] {
        match self {
            DemucsModel::Htdemucs | DemucsModel::HdemucsHigh => {
                &["drums", "bass", "other", "vocals"]
            }
            DemucsModel::Mdx | DemucsModel::MdxQ => &["vocals", "instrumental"],
        }
    }

    pub fn all() -> &'static [DemucsModel] {
        &[
            DemucsModel::Htdemucs,
            DemucsModel::HdemucsHigh,
            DemucsModel::Mdx,
            DemucsModel::MdxQ,
        ]
    }
}

/// Provider Demucs local pour la séparation de sources.
pub struct DemucsProvider {
    model: DemucsModel,
    provider_id: String,
    python_bin: String,
}

impl DemucsProvider {
    /// Crée un provider Demucs.
    pub fn new(
        provider_id: String,
        model: DemucsModel,
        python_bin: Option<String>,
    ) -> AppResult<Self> {
        let python_bin = python_bin.unwrap_or_else(|| "python3".to_string());
        // Vérifier que demucs est installé
        let output = std::process::Command::new(&python_bin)
            .args(["-m", "demucs", "--help"])
            .output();
        if output.is_err() || !output.as_ref().unwrap().status.success() {
            return Err(AppError::Validation(
                "demucs non installé (pip install demucs)".to_string(),
            ));
        }
        Ok(Self {
            model,
            provider_id,
            python_bin,
        })
    }

    /// Sépare un fichier audio en stems.
    pub fn separate_file(
        &self,
        input_path: &Path,
        output_dir: &Path,
    ) -> AppResult<SeparationResult> {
        use std::process::Command;
        let output = Command::new(&self.python_bin)
            .args([
                "-m",
                "demucs",
                "--model",
                self.model.name(),
                "--out",
                output_dir.to_str().unwrap(),
                input_path.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| AppError::Validation(format!("demucs introuvable: {e}")))?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            return Err(AppError::Validation(format!("échec demucs: {err}")));
        }

        // Lire les fichiers générés
        let mut stems = Vec::new();
        let model_dir = output_dir
            .join(self.model.name())
            .join(input_path.file_stem().unwrap());
        for stem_name in self.model.stems() {
            let stem_path = model_dir.join(format!("{}.wav", stem_name));
            if stem_path.exists() {
                stems.push(SeparationStem {
                    name: stem_name.to_string(),
                    path: stem_path.to_string_lossy().to_string(),
                });
            }
        }

        Ok(SeparationResult {
            stems,
            model: self.model.name().to_string(),
        })
    }
}

impl SourceSeparationProvider for DemucsProvider {
    fn separate_file(&self, input_path: &Path, output_dir: &Path) -> AppResult<SeparationResult> {
        DemucsProvider::separate_file(self, input_path, output_dir)
    }

    fn supported_stems(&self) -> Vec<String> {
        self.model
            .stems()
            .iter()
            .map(|stem| stem.to_string())
            .collect()
    }
}
