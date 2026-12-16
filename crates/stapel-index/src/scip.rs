//! Reader of a SCIP index: the documents, and per occurrence its line, symbol, name and role.

use ::scip::types::Index;

/// The role bit of a definition in `Occurrence.symbol_roles`.
const DEFINITION: i32 = 1;

/// One occurrence of a symbol in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occurrence {
    /// 1-based line of the start of the range.
    pub line: u32,
    pub symbol: String,
    /// The name of the symbol (its last descriptor); `None` for a `local` symbol or one that does not parse.
    pub name: Option<String>,
    pub definition: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub path: String,
    pub occurrences: Vec<Occurrence>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Precise {
    pub documents: Vec<Document>,
}

fn name_of(symbol: &str) -> Option<String> {
    if symbol.is_empty() || ::scip::symbol::is_local_symbol(symbol) {
        return None;
    }
    let parsed = ::scip::symbol::parse_symbol(symbol).ok()?;
    let last = parsed.descriptors.last()?;
    (!last.name.is_empty()).then(|| last.name.clone())
}

/// Reads the bytes of a SCIP index. Bytes that are not protobuf, or an index with no document and no
/// metadata, are refused.
pub fn read(bytes: &[u8]) -> Result<Precise, String> {
    use protobuf::Message;
    let index = Index::parse_from_bytes(bytes).map_err(|e| format!("not a SCIP index: {e}"))?;
    if index.documents.is_empty() && index.metadata.is_none() {
        return Err("not a SCIP index: no document and no metadata".to_string());
    }
    let documents = index
        .documents
        .iter()
        .map(|d| Document {
            path: d.relative_path.clone(),
            occurrences: d
                .occurrences
                .iter()
                .filter(|o| matches!(o.range.len(), 3 | 4))
                .map(|o| Occurrence {
                    line: (o.range[0].max(0) as u32) + 1,
                    symbol: o.symbol.clone(),
                    name: name_of(&o.symbol),
                    definition: o.symbol_roles & DEFINITION != 0,
                })
                .collect(),
        })
        .collect();
    Ok(Precise { documents })
}
