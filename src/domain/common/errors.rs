pub mod room;

#[derive(Debug, thiserror::Error)]
#[allow(unused)]
pub enum AppError<E> {
    #[error(transparent)]
    Expected(E),
    #[error(transparent)]
    Unexpected(#[from] anyhow::Error),
}

/// Generates `impl<E> From<$t> for AppError<E>` wrapping each type as `Unexpected`.
#[macro_export]
macro_rules! into_unexpected {
    ($($t:ty),* $(,)?) => {
        $(
            impl<E> From<$t> for $crate::domain::common::errors::AppError<E> {
                fn from(err: $t) -> Self {
                    Self::Unexpected(err.into())
                }
            }
        )*
    };
}
