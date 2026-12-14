use std::sync::Arc;

use async_trait::async_trait;
use open_home_documents::{Documents, Model};
use open_mikrotik_app::{RouterError, StorePort};
use open_mikrotik_domain::{Router, RouterId};
use serde::{Deserialize, Serialize};

/// The plugin and the schema of its documents. A step is added when the form of one changes.
pub const MODEL: Model = Model {
    app: "open-mikrotik",
    version: env!("CARGO_PKG_VERSION"),
    steps: &[],
};

const ROUTERS: &str = "routers";

#[derive(Serialize, Deserialize)]
struct KeptRouter {
    name: String,
    address: String,
    internet: String,
}

/// Keeps routers as documents.
#[derive(Clone)]
pub struct DocumentStore(Arc<dyn Documents>);

impl std::fmt::Debug for DocumentStore {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DocumentStore")
            .finish_non_exhaustive()
    }
}

impl DocumentStore {
    pub fn new(documents: Arc<dyn Documents>) -> Self {
        Self(documents)
    }
}

fn failed(error: impl ToString) -> RouterError {
    RouterError::Store(error.to_string())
}

#[async_trait]
impl StorePort for DocumentStore {
    async fn routers(&self) -> Result<Vec<Router>, RouterError> {
        let documents = self.0.list(ROUTERS, "").await.map_err(failed)?;
        let read = documents.into_iter().map(|document| {
            let kept: KeptRouter = serde_json::from_value(document.value).map_err(failed)?;
            Ok(Router {
                id: RouterId::new(document.key),
                name: kept.name,
                address: Router::parse_address(&kept.address)?,
                internet: kept.internet,
            })
        });
        read.collect()
    }

    async fn keep(&self, router: &Router) -> Result<(), RouterError> {
        let kept = KeptRouter {
            name: router.name.clone(),
            address: router.address.to_string(),
            internet: router.internet.clone(),
        };
        let kept = serde_json::to_value(kept).map_err(failed)?;
        let kept = self.0.put(ROUTERS, router.id.as_str(), kept).await;
        kept.map_err(failed)
    }

    async fn forget(&self, id: &RouterId) -> Result<(), RouterError> {
        let gone = self.0.delete(ROUTERS, id.as_str()).await;
        gone.map(drop).map_err(failed)
    }
}

#[cfg(test)]
mod tests {
    use open_home_documents::MemoryDocuments;

    use super::*;

    #[tokio::test]
    async fn a_router_is_kept_until_it_is_forgotten() {
        let store = DocumentStore::new(Arc::new(MemoryDocuments::default()));
        let router = Router {
            id: RouterId::new("router-1"),
            name: "Router".to_owned(),
            address: Router::parse_address("192.168.88.1").expect("address"),
            internet: "ether1".to_owned(),
        };
        store.keep(&router).await.expect("keep");
        assert_eq!(store.routers().await, Ok(vec![router.clone()]));
        store.forget(&router.id).await.expect("forget");
        assert!(store.routers().await.expect("routers").is_empty());
    }

    #[tokio::test]
    async fn a_document_that_makes_no_sense_is_named() {
        let documents = Arc::new(MemoryDocuments::default());
        let wrong = serde_json::json!({ "name": "Router" });
        documents
            .put(ROUTERS, "router-1", wrong)
            .await
            .expect("put");
        let read = DocumentStore::new(documents).routers().await;
        assert!(matches!(read, Err(RouterError::Store(_))));
    }
}
