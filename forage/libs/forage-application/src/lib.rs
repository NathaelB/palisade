//! Service applicatif : orchestre normalisation → parsing → engine.

use forage_domain::Engine;
use forage_ports::{assemble, DetectUseCase, DocumentParser, Normalizer};
use palisade_contract::Finding;
use thiserror::Error;

pub struct DetectionService<N: Normalizer, P: DocumentParser> {
    normalizer: N,
    parser: P,
    engine: Engine,
}

impl<N: Normalizer, P: DocumentParser> DetectionService<N, P> {
    pub fn new(normalizer: N, parser: P, engine: Engine) -> Self {
        Self {
            normalizer,
            parser,
            engine,
        }
    }
}

#[derive(Debug, Error)]
pub enum DetectionError {
    #[error("normalize failed: {0}")]
    Normalize(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("parse failed: {0}")]
    Parse(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl<N: Normalizer, P: DocumentParser> DetectUseCase for DetectionService<N, P> {
    type Error = DetectionError;

    fn detect(&self, raw: &str) -> Result<Vec<Finding>, Self::Error> {
        let out = self
            .normalizer
            .normalize(raw)
            .map_err(|e| DetectionError::Normalize(Box::new(e)))?;
        let channels = self
            .parser
            .parse(&out.normalized_text)
            .map_err(|e| DetectionError::Parse(Box::new(e)))?;
        let doc = assemble(out, channels);
        Ok(self.engine.run(&doc))
    }
}
