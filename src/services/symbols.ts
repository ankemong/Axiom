/**
 * Symbol types for frontend consumption.
 */

export type SymbolKind =
  | 'function'
  | 'class'
  | 'interface'
  | 'module'
  | 'variable'
  | 'constant'
  | 'enum'
  | 'enumVariant'
  | 'typeAlias'
  | 'macro'
  | 'property'
  | 'import'
  | 'unknown'

export interface SymbolLocation {
  path: string
  startLine: number
  startColumn: number
  endLine: number
  endColumn: number
}

export interface Symbol {
  id: string
  name: string
  kind: SymbolKind
  location: SymbolLocation
  container?: string
  documentation?: string
  signature?: string
  visibility?: string
}

export interface SymbolReference {
  symbolId: string
  location: SymbolLocation
  isWrite: boolean
}

export interface SearchResult {
  symbol: Symbol
  score: number
  matches: Array<{
    start: number
    end: number
  }>
}
