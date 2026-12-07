#[derive(thiserror::Error, Debug)]
pub enum MailerError {
    #[error(transparent)]
    LetttreError(#[from] lettre::error::Error),
}
