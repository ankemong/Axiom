//! Symbol kinds and definitions.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Kind of symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SymbolKind {
    /// A function or method
    Function,
    /// A class or struct
    Class,
    /// An interface or trait
    Interface,
    /// A module or namespace
    Module,
    /// A variable or field
    Variable,
    /// A constant
    Constant,
    /// An enum
    Enum,
    /// An enum variant
    EnumVariant,
    /// A type alias
    TypeAlias,
    /// A macro
    Macro,
    /// A property
    Property,
    /// An import statement
    Import,
    /// Unknown
    Unknown,
}

impl PartialOrd for SymbolKind {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SymbolKind {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Order by display name for consistent sorting
        self.display_name().cmp(other.display_name())
    }
}

impl SymbolKind {
    /// Get a display name for the kind.
    pub fn display_name(&self) -> &'static str {
        match self {
            SymbolKind::Function => "function",
            SymbolKind::Class => "class",
            SymbolKind::Interface => "interface",
            SymbolKind::Module => "module",
            SymbolKind::Variable => "variable",
            SymbolKind::Constant => "constant",
            SymbolKind::Enum => "enum",
            SymbolKind::EnumVariant => "enum variant",
            SymbolKind::TypeAlias => "type alias",
            SymbolKind::Macro => "macro",
            SymbolKind::Property => "property",
            SymbolKind::Import => "import",
            SymbolKind::Unknown => "unknown",
        }
    }

    /// Get an icon for the kind.
    pub fn icon(&self) -> &'static str {
        match self {
            SymbolKind::Function => "ƒ",
            SymbolKind::Class => "C",
            SymbolKind::Interface => "I",
            SymbolKind::Module => "M",
            SymbolKind::Variable => "v",
            SymbolKind::Constant => "K",
            SymbolKind::Enum => "E",
            SymbolKind::EnumVariant => "e",
            SymbolKind::TypeAlias => "T",
            SymbolKind::Macro => "!",
            SymbolKind::Property => "p",
            SymbolKind::Import => "→",
            SymbolKind::Unknown => "?",
        }
    }
}

/// Location of a symbol in source code.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SymbolLocation {
    /// File path
    pub path: PathBuf,
    /// Start line (1-indexed)
    pub start_line: usize,
    /// Start column (1-indexed)
    pub start_column: usize,
    /// End line (1-indexed)
    pub end_line: usize,
    /// End column (1-indexed)
    pub end_column: usize,
}

impl SymbolLocation {
    /// Create a new location.
    pub fn new(
        path: PathBuf,
        start_line: usize,
        start_column: usize,
        end_line: usize,
        end_column: usize,
    ) -> Self {
        Self {
            path,
            start_line,
            start_column,
            end_line,
            end_column,
        }
    }

    /// Check if this location contains a position.
    pub fn contains(&self, line: usize, column: usize) -> bool {
        if line < self.start_line || line > self.end_line {
            return false;
        }
        if line == self.start_line && column < self.start_column {
            return false;
        }
        if line == self.end_line && column > self.end_column {
            return false;
        }
        true
    }
}

/// A symbol definition in source code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Symbol {
    /// Unique identifier for the symbol
    pub id: String,
    /// Symbol name
    pub name: String,
    /// Symbol kind
    pub kind: SymbolKind,
    /// Location of the symbol definition
    pub location: SymbolLocation,
    /// Containing scope (e.g., class name for a method)
    pub container: Option<String>,
    /// Documentation string
    pub documentation: Option<String>,
    /// Signature (for functions)
    pub signature: Option<String>,
    /// Visibility
    pub visibility: Option<String>,
}

impl Symbol {
    /// Create a new symbol.
    pub fn new(
        id: String,
        name: String,
        kind: SymbolKind,
        location: SymbolLocation,
    ) -> Self {
        Self {
            id,
            name,
            kind,
            location,
            container: None,
            documentation: None,
            signature: None,
            visibility: None,
        }
    }

    /// Get the qualified name (with container).
    pub fn qualified_name(&self) -> String {
        if let Some(container) = &self.container {
            format!("{}::{}", container, self.name)
        } else {
            self.name.clone()
        }
    }
}

/// A reference to a symbol.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolReference {
    /// The symbol being referenced
    pub symbol_id: String,
    /// Location of the reference
    pub location: SymbolLocation,
    /// Whether this is a write reference
    pub is_write: bool,
}

impl SymbolReference {
    /// Create a new reference.
    pub fn new(symbol_id: String, location: SymbolLocation, is_write: bool) -> Self {
        Self {
            symbol_id,
            location,
            is_write,
        }
    }
}

/// An import statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Import {
    /// The imported name
    pub name: String,
    /// The source module/path
    pub source: String,
    /// Whether it's a default import
    pub is_default: bool,
    /// Location of the import statement
    pub location: SymbolLocation,
}
