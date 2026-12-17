#[derive(Debug, thiserror::Error)]
#[allow(unused)]
pub enum AppError<E> {
    #[error(transparent)]
    Expected(E),
    #[error(transparent)]
    Unexpected(#[from] anyhow::Error),
}
