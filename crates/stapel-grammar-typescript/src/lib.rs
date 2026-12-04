//! The TypeScript grammars as a library of their own: `stapel grammar build` builds it, `stapel` loads it.
//! One library holds two languages: `typescript` and `tsx` (which also parses JavaScript).

/// The tree-sitter language of TypeScript, as the pointer that `tree_sitter::Language` is made from.
#[unsafe(no_mangle)]
pub extern "C" fn stapel_grammar_typescript() -> *const () {
    // SAFETY: `LANGUAGE_TYPESCRIPT` is the function `tree-sitter-typescript` exports for this purpose.
    unsafe { tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into_raw()() }
}

/// The tree-sitter language of TSX, the same way.
#[unsafe(no_mangle)]
pub extern "C" fn stapel_grammar_tsx() -> *const () {
    // SAFETY: `LANGUAGE_TSX` is the function `tree-sitter-typescript` exports for this purpose.
    unsafe { tree_sitter_typescript::LANGUAGE_TSX.into_raw()() }
}
