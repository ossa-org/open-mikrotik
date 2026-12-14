use open_mikrotik_domain::DomainError;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RouterError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("there is no such router")]
    NotFound,
    #[error("this router is already here")]
    AlreadyHere,
    #[error("the router does not answer")]
    Unreachable,
    #[error("the router does not show its graphs")]
    Closed,
    #[error("this is not a MikroTik router")]
    Stranger,
    #[error("the router answered in a way that makes no sense")]
    Nonsense,
    #[error("the routers were not kept: {0}")]
    Store(String),
}

impl RouterError {
    /// A short name for the page.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Domain(_) => "invalid",
            Self::NotFound => "not-found",
            Self::AlreadyHere => "already-here",
            Self::Unreachable => "unreachable",
            Self::Closed => "closed",
            Self::Stranger => "stranger",
            Self::Nonsense => "nonsense",
            Self::Store(_) => "store",
        }
    }
}
