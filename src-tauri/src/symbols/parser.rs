//! Symbol parser for extracting symbols from source code.

use std::path::PathBuf;
use anyhow::Result;

use super::kinds::{Symbol, SymbolKind, SymbolLocation};

/// Symbol indexer that extracts symbols from source files.
pub struct SymbolIndexer {
    /// Supported file extensions
    supported_extensions: Vec<&'static str>,
}

impl SymbolIndexer {
    /// Create a new symbol indexer.
    pub fn new() -> Self {
        Self {
            supported_extensions: vec![
                "rs", "ts", "tsx", "js", "jsx",
                "py", "go", "java", "kt", "swift",
                "c", "cpp", "h", "hpp", "cs",
            ],
        }
    }

    /// Check if a file extension is supported.
    pub fn is_supported(&self, extension: &str) -> bool {
        self.supported_extensions.contains(&extension)
    }

    /// Index a file and extract symbols.
    pub fn index_file(&self, path: &PathBuf, content: &str) -> Result<Vec<Symbol>> {
        let extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let symbols = match extension {
            "rs" => self.parse_rust(path, content),
            "ts" | "tsx" => self.parse_typescript(path, content),
            "js" | "jsx" => self.parse_javascript(path, content),
            "py" => self.parse_python(path, content),
            _ => self.parse_generic(path, content),
        };

        Ok(symbols)
    }

    /// Parse Rust code for symbols.
    fn parse_rust(&self, path: &PathBuf, content: &str) -> Vec<Symbol> {
        let mut symbols = Vec::new();
        let file_id = path.to_string_lossy().to_string();

        for (line_num, line) in content.lines().enumerate() {
            let trimmed = line.trim();

            // Function definitions
            if trimmed.starts_with("fn ") || trimmed.starts_with("pub fn ") || trimmed.starts_with("async fn ") {
                if let Some(name) = extract_function_name(trimmed) {
                    let id = format!("{}:fn:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    let mut symbol = Symbol::new(id, name, SymbolKind::Function, location);
                    symbol.signature = Some(trimmed.to_string());
                    symbols.push(symbol);
                }
            }

            // Struct definitions
            if trimmed.starts_with("struct ") || trimmed.starts_with("pub struct ") {
                if let Some(name) = extract_struct_name(trimmed) {
                    let id = format!("{}:struct:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::Class, location));
                }
            }

            // Enum definitions
            if trimmed.starts_with("enum ") || trimmed.starts_with("pub enum ") {
                if let Some(name) = extract_enum_name(trimmed) {
                    let id = format!("{}:enum:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::Enum, location));
                }
            }

            // Trait definitions
            if trimmed.starts_with("trait ") || trimmed.starts_with("pub trait ") {
                if let Some(name) = extract_trait_name(trimmed) {
                    let id = format!("{}:trait:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::Interface, location));
                }
            }

            // Const definitions
            if trimmed.starts_with("const ") || trimmed.starts_with("pub const ") {
                if let Some(name) = extract_const_name(trimmed) {
                    let id = format!("{}:const:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::Constant, location));
                }
            }
        }

        symbols
    }

    /// Parse TypeScript code for symbols.
    fn parse_typescript(&self, path: &PathBuf, content: &str) -> Vec<Symbol> {
        let mut symbols = Vec::new();
        let file_id = path.to_string_lossy().to_string();

        for (line_num, line) in content.lines().enumerate() {
            let trimmed = line.trim();

            // Function definitions
            if trimmed.contains("function ") {
                if let Some(name) = extract_ts_function_name(trimmed) {
                    let id = format!("{}:fn:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    let mut symbol = Symbol::new(id, name, SymbolKind::Function, location);
                    symbol.signature = Some(trimmed.to_string());
                    symbols.push(symbol);
                }
            }

            // Class definitions
            if trimmed.starts_with("class ") || trimmed.contains(" class ") {
                if let Some(name) = extract_class_name(trimmed) {
                    let id = format!("{}:class:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::Class, location));
                }
            }

            // Interface definitions
            if trimmed.starts_with("interface ") {
                if let Some(name) = extract_interface_name(trimmed) {
                    let id = format!("{}:interface:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::Interface, location));
                }
            }

            // Type definitions
            if trimmed.starts_with("type ") {
                if let Some(name) = extract_type_name(trimmed) {
                    let id = format!("{}:type:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::TypeAlias, location));
                }
            }

            // Const/let/var definitions
            if trimmed.starts_with("const ") || trimmed.starts_with("let ") || trimmed.starts_with("var ") {
                if let Some(name) = extract_variable_name(trimmed) {
                    let kind = if trimmed.starts_with("const ") {
                        SymbolKind::Constant
                    } else {
                        SymbolKind::Variable
                    };
                    let id = format!("{}:var:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, kind, location));
                }
            }
        }

        symbols
    }

    /// Parse JavaScript code for symbols.
    fn parse_javascript(&self, path: &PathBuf, content: &str) -> Vec<Symbol> {
        // JavaScript is similar to TypeScript
        self.parse_typescript(path, content)
    }

    /// Parse Python code for symbols.
    fn parse_python(&self, path: &PathBuf, content: &str) -> Vec<Symbol> {
        let mut symbols = Vec::new();
        let file_id = path.to_string_lossy().to_string();

        for (line_num, line) in content.lines().enumerate() {
            let trimmed = line.trim();

            // Function definitions
            if trimmed.starts_with("def ") {
                if let Some(name) = extract_py_function_name(trimmed) {
                    let id = format!("{}:fn:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    let mut symbol = Symbol::new(id, name, SymbolKind::Function, location);
                    symbol.signature = Some(trimmed.to_string());
                    symbols.push(symbol);
                }
            }

            // Class definitions
            if trimmed.starts_with("class ") {
                if let Some(name) = extract_class_name(trimmed) {
                    let id = format!("{}:class:{}", file_id, name);
                    let location = SymbolLocation::new(
                        path.clone(),
                        line_num + 1,
                        find_column(line, &name),
                        line_num + 1,
                        find_column(line, &name) + name.len(),
                    );
                    symbols.push(Symbol::new(id, name, SymbolKind::Class, location));
                }
            }
        }

        symbols
    }

    /// Generic parser for unknown file types.
    fn parse_generic(&self, path: &PathBuf, _content: &str) -> Vec<Symbol> {
        // For unknown file types, just return empty
        let _ = path;
        Vec::new()
    }
}

impl Default for SymbolIndexer {
    fn default() -> Self {
        Self::new()
    }
}

// --- Helper functions ---

fn find_column(line: &str, name: &str) -> usize {
    line.find(name).map(|i| i + 1).unwrap_or(1)
}

fn extract_function_name(line: &str) -> Option<String> {
    // Match: fn name( or pub fn name( or async fn name(
    let line = line.trim_start_matches("pub ")
        .trim_start_matches("async ")
        .trim_start_matches("fn ");
    let name = line.split('(').next()?.split('<').next()?.trim();
    if name.is_empty() || name.starts_with('"') {
        return None;
    }
    Some(name.to_string())
}

fn extract_struct_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("pub ").trim_start_matches("struct ");
    let name = line.split('{').next()?.split('<').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_enum_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("pub ").trim_start_matches("enum ");
    let name = line.split('{').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_trait_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("pub ").trim_start_matches("trait ");
    let name = line.split('{').next()?.split(':').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_const_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("pub ").trim_start_matches("const ");
    let name = line.split(':').next()?.split('=').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_ts_function_name(line: &str) -> Option<String> {
    // Match: function name( or export function name( or const name = (
    if line.contains("function ") {
        let parts: Vec<&str> = line.split("function ").collect();
        if parts.len() > 1 {
            let name = parts[1].split('(').next()?.trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

fn extract_class_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("export ")
        .trim_start_matches("public ")
        .trim_start_matches("class ");
    let name = line.split('{').next()?.split(':').next()?.split('<').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_interface_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("export ").trim_start_matches("interface ");
    let name = line.split('{').next()?.split('<').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_type_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("export ").trim_start_matches("type ");
    let name = line.split('=').next()?.split('<').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_variable_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("export ")
        .trim_start_matches("const ")
        .trim_start_matches("let ")
        .trim_start_matches("var ");
    let name = line.split('=').next()?.split(':').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

fn extract_py_function_name(line: &str) -> Option<String> {
    let line = line.trim_start_matches("async ").trim_start_matches("def ");
    let name = line.split('(').next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}
