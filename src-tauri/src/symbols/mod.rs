//! Symbol graph and navigation engine.
//!
//! This module provides:
//! - Symbol definitions and metadata
//! - Symbol graph for tracking relationships
//! - Navigation capabilities (go to definition, find references)
//! - File-to-symbol indexing

mod graph;
mod kinds;
mod parser;
mod indexer;

pub use graph::SymbolGraph;
pub use kinds::{Symbol, SymbolKind, SymbolLocation, SymbolReference};
pub use indexer::SymbolIndexer;

use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use anyhow::Result;

/// Symbol service that coordinates indexing and navigation.
pub struct SymbolService {
    /// Symbol graph
    graph: Arc<RwLock<SymbolGraph>>,
    /// Symbol indexer
    indexer: SymbolIndexer,
}

impl SymbolService {
    /// Create a new symbol service.
    pub fn new() -> Self {
        Self {
            graph: Arc::new(RwLock::new(SymbolGraph::new())),
            indexer: SymbolIndexer::new(),
        }
    }

    /// Index a file for symbols.
    pub async fn index_file(&self, path: &PathBuf, content: &str) -> Result<()> {
        let symbols = self.indexer.index_file(path, content)?;
        let mut graph = self.graph.write().await;
        graph.add_symbols(path, symbols);
        Ok(())
    }

    /// Remove symbols for a file.
    pub async fn remove_file(&self, path: &PathBuf) {
        let mut graph = self.graph.write().await;
        graph.remove_file(path);
    }

    /// Find the definition of a symbol.
    pub async fn goto_definition(&self, location: &SymbolLocation) -> Option<SymbolLocation> {
        let graph = self.graph.read().await;
        graph.find_definition(location)
    }

    /// Find all references to a symbol.
    pub async fn find_references(&self, location: &SymbolLocation) -> Vec<SymbolReference> {
        let graph = self.graph.read().await;
        graph.find_references(location)
    }

    /// Get all symbols in a file.
    pub async fn get_file_symbols(&self, path: &PathBuf) -> Vec<Symbol> {
        let graph = self.graph.read().await;
        graph.get_file_symbols(path)
    }

    /// Search for symbols by name.
    pub async fn search_symbols(&self, query: &str) -> Vec<Symbol> {
        let graph = self.graph.read().await;
        graph.search_symbols(query)
    }

    /// Get the symbol graph.
    pub async fn get_graph(&self) -> SymbolGraph {
        let graph = self.graph.read().await;
        graph.clone()
    }
}

impl Default for SymbolService {
    fn default() -> Self {
        Self::new()
    }
}
