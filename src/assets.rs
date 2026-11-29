//! Paths of the fetched dictionaries and models (see `scripts/fetch-assets.sh`).

use std::path::{Path, PathBuf};

use anyhow::bail;

use crate::engine::{Engine, EngineOptions};

/// zenz v3.1 model size.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Model {
    Xsmall,
    Small,
}

impl Model {
    pub fn name(self) -> &'static str {
        match self {
            Model::Xsmall => "xsmall",
            Model::Small => "small",
        }
    }

    /// Mean latency in the sweet-ime README ("+ zenz" configuration), in milliseconds.
    pub fn readme_mean_ms(self) -> f64 {
        match self {
            Model::Xsmall => 3.4,
            Model::Small => 12.4,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Assets {
    pub root: PathBuf,
}

impl Assets {
    /// Finds the assets directory: `$TACITYPE_ASSETS`, then `./assets`, then
    /// `assets` under the crate root. The chosen root must contain `system.dict`.
    pub fn locate() -> anyhow::Result<Assets> {
        let mut tried = Vec::new();
        if let Some(dir) = std::env::var_os("TACITYPE_ASSETS") {
            let root = PathBuf::from(dir);
            return Self::check(root, "TACITYPE_ASSETS");
        }
        for root in [
            PathBuf::from("assets"),
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"),
        ] {
            if root.join("system.dict").exists() {
                return Ok(Assets { root });
            }
            tried.push(root.display().to_string());
        }
        bail!(
            "system.dict が見つかりません（探した場所: {}）。devShell の中で scripts/fetch-assets.sh を実行してください",
            tried.join(", ")
        )
    }

    fn check(root: PathBuf, source: &str) -> anyhow::Result<Assets> {
        if root.join("system.dict").exists() {
            Ok(Assets { root })
        } else {
            bail!(
                "{source} が指す {} に system.dict がありません。devShell の中で scripts/fetch-assets.sh を実行してください",
                root.display()
            )
        }
    }

    pub fn system_dict(&self) -> PathBuf {
        self.root.join("system.dict")
    }

    /// Hugging Face model directory (`config.json`, `vocab.json`, `merges.txt`, `model.safetensors`).
    pub fn zenz_dir(&self, m: Model) -> PathBuf {
        self.root.join(format!("zenz-v3.1-{}", m.name()))
    }

    /// sudachi.rs analysis dictionary.
    pub fn sudachi_dict(&self) -> PathBuf {
        self.root.join("sudachi").join("system_core.dic")
    }

    /// Opens the judgment engine (sekkai-rule) on the system dictionary and the zenz
    /// model `model`. Every tacitype engine load goes through here.
    pub fn load_engine(&self, model: Model, opts: EngineOptions) -> anyhow::Result<Engine> {
        Engine::load(&self.system_dict(), &self.zenz_dir(model), opts)
    }
}
