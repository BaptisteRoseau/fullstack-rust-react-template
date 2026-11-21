use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigParsingError {
    #[error("'{0}' does not exist")]
    NotFound(String),
    #[error("MissingPemPubCert")]
    MissingPemPubCert,
    #[error("MissingPemPrivKey")]
    MissingPemPrivKey,
    #[error("DefaultPasswordSaltInReleaseMode")]
    DefaultPasswordSaltInReleaseMode,
    #[error("The dummy Stripe secret key cannot be used in live mode")]
    DummyStripeKeyInLiveMode,
    #[error("A custom Stripe base URL cannot be used in live mode")]
    StripeBaseUrlInLiveMode,
    #[error("IO Error")]
    IoError(#[from] std::io::Error),
    #[error("Cannot parse the given YAML file")]
    ParsingError(#[from] serde_yaml::Error),
}
