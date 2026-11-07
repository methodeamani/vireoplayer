use serde::ser::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("erreur de base de données : {0}")]
    Database(#[from] rusqlite::Error),
    #[error("erreur d'entrée/sortie : {0}")]
    Io(#[from] std::io::Error),
    #[error("erreur du moteur : {0}")]
    Engine(String),
    #[error("validation : {0}")]
    Validation(String),
    #[error("non pris en charge : {0}")]
    Unsupported(String),
    #[error("élément introuvable : {0}")]
    NotFound(String),
    #[error("état interne verrouillé")]
    Lock,
    #[error("erreur de sérialisation : {0}")]
    Json(#[from] serde_json::Error),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<libvlc_bridge::BridgeError> for AppError {
    fn from(error: libvlc_bridge::BridgeError) -> Self {
        Self::Engine(error.to_string())
    }
}

impl From<String> for AppError {
    fn from(error: String) -> Self {
        Self::Validation(error)
    }
}

impl From<&str> for AppError {
    fn from(error: &str) -> Self {
        Self::Validation(error.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
