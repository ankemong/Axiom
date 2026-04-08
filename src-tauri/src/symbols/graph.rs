//! Symbol graph for tracking relationships between symbols.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use super::kinds::{Symbol, SymbolKind, SymbolLocation, SymbolReference};

/// Graph of symbols and their relationships.
#[derive(Debug, Clone, Default)]
pub struct SymbolGraph {
    /// Symbols by ID
    symbols: HashMap<String, Symbol>,
    /// Symbols by file path
    file_symbols: HashMap<PathBuf, Vec<String>>,
    /// Symbol name index (for search)
    name_index: HashMap<String, Vec<String>>,
    /// References to symbols
    references: HashMap<String, Vec<SymbolReference>>,
    /// Definition locations to symbol IDs
    definition_index: HashMap<PathBuf, Vec<(usize, usize, String)>>,
}

impl SymbolGraph {
    /// Create a new symbol graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add symbols for a file.
    pub fn add_symbols(&mut self, file: &PathBuf, symbols: Vec<Symbol>) {
        // Remove old symbols for this file
        self.remove_file(file);

        let mut file_symbol_ids = Vec::new();

        for symbol in symbols {
            let symbol_id = symbol.id.clone();
            let name = symbol.name.clone();

            // Add to symbols map
            self.symbols.insert(symbol_id.clone(), symbol.clone());

            // Add to file symbols
            file_symbol_ids.push(symbol_id.clone());

            // Add to name index
            self.name_index
                .entry(name.to_lowercase())
                .or_default()
                .push(symbol_id.clone());

            // Add to definition index
            self.definition_index
                .entry(file.clone())
                .or_default()
                .push((
                    symbol.location.start_line,
                    symbol.location.start_column,
                    symbol_id,
                ));
        }

        self.file_symbols.insert(file.clone(), file_symbol_ids);
    }

    /// Remove all symbols for a file.
    pub fn remove_file(&mut self, file: &PathBuf) {
        if let Some(symbol_ids) = self.file_symbols.remove(file) {
            for id in symbol_ids {
                if let Some(symbol) = self.symbols.remove(&id) {
                    // Remove from name index
                    if let Some(name_ids) = self.name_index.get_mut(&symbol.name.to_lowercase()) {
                        name_ids.retain(|s| s != &id);
                    }
                }
                // Remove references
                self.references.remove(&id);
            }
        }
        self.definition_index.remove(file);
    }

    /// Get a symbol by ID.
    pub fn get_symbol(&self, id: &str) -> Option<&Symbol> {
        self.symbols.get(id)
    }

    /// Get all symbols in a file.
    pub fn get_file_symbols(&self, file: &PathBuf) -> Vec<Symbol> {
        let ids = self.file_symbols.get(file).cloned().unwrap_or_default();
        ids.iter()
            .filter_map(|id| self.symbols.get(id).cloned())
            .collect()
    }

    /// Find a symbol at a location.
    pub fn find_symbol_at(&self, location: &SymbolLocation) -> Option<&Symbol> {
        let entries = self.definition_index.get(&location.path)?;
        for (line, col, id) in entries {
            if *line == location.start_line && *col == location.start_column {
                return self.symbols.get(id);
            }
        }
        None
    }

    /// Find the definition location for a symbol at a given location.
    pub fn find_definition(&self, location: &SymbolLocation) -> Option<SymbolLocation> {
        // Try to find symbol at location
        if let Some(symbol) = self.find_symbol_at(location) {
            return Some(symbol.location.clone());
        }

        // Try to find a symbol that contains this location
        let entries = self.definition_index.get(&location.path)?;
        for (_, _, id) in entries {
            if let Some(symbol) = self.symbols.get(id) {
                if symbol.location.contains(location.start_line, location.start_column) {
                    return Some(symbol.location.clone());
                }
            }
        }

        None
    }

    /// Find all references to a symbol.
    pub fn find_references(&self, location: &SymbolLocation) -> Vec<SymbolReference> {
        if let Some(symbol) = self.find_symbol_at(location) {
            self.references
                .get(&symbol.id)
                .cloned()
                .unwrap_or_default()
        } else {
            Vec::new()
        }
    }

    /// Search for symbols by name.
    pub fn search_symbols(&self, query: &str) -> Vec<Symbol> {
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();

        for (name, ids) in &self.name_index {
            if name.contains(&query_lower) {
                for id in ids {
                    if let Some(symbol) = self.symbols.get(id) {
                        results.push(symbol.clone());
                    }
                }
            }
        }

        // Sort by relevance (exact match first, then by kind)
        results.sort_by(|a, b| {
            let a_exact = a.name.to_lowercase() == query_lower;
            let b_exact = b.name.to_lowercase() == query_lower;
            if a_exact != b_exact {
                return b_exact.cmp(&a_exact);
            }
            a.kind.cmp(&b.kind)
        });

        results
    }

    /// Add a reference to a symbol.
    pub fn add_reference(&mut self, symbol_id: &str, reference: SymbolReference) {
        self.references
            .entry(symbol_id.to_string())
            .or_default()
            .push(reference);
    }

    /// Get the number of symbols.
    pub fn symbol_count(&self) -> usize {
        self.symbols.len()
    }

    /// Get the number of files indexed.
    pub fn file_count(&self) -> usize {
        self.file_symbols.len()
    }
}
