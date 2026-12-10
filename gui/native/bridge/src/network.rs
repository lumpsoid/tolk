//! Where the pack manager gets its bytes: HTTP in the app, canned bytes in tests.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use ureq::Agent;
use ureq::tls::{TlsConfig, TlsProvider};

/// A body as it arrives.
pub type Body = Box<dyn Read + Send>;

pub trait Network: Send + Sync + 'static {
    /// GETs `url`. Blocks until the response starts, so it runs on a worker thread; the body is
    /// read as it arrives.
    fn get(&self, url: &str) -> Result<Body, String>;
}

/// The network as it is, over HTTPS.
pub struct Live {
    agent: Agent,
}

/// A connection that sends nothing for this long fails, so a stalled download ends rather than
/// hanging where it cannot be cancelled.
const TIMEOUT: Duration = Duration::from_secs(30);

impl Live {
    // ring is deprecated in rustls for lacking post-quantum key exchange. Downloads are public
    // data checked against the catalog's sha256, and ring cross-builds for android without the
    // cmake/bindgen steps aws-lc-rs may need.
    #[allow(deprecated)]
    pub fn new() -> Live {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::Rustls)
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .timeout_connect(Some(TIMEOUT))
            .timeout_recv_response(Some(TIMEOUT))
            .timeout_per_read(Some(TIMEOUT))
            .build()
            .new_agent();
        Live { agent }
    }
}

impl Network for Live {
    fn get(&self, url: &str) -> Result<Body, String> {
        let response = self
            .agent
            .get(url)
            .call()
            .map_err(|error| error.to_string())?;
        Ok(Box::new(response.into_body().into_reader()))
    }
}
