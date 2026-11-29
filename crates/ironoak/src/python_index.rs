//! Safe access to the assembly Python declaration scanner.
//!
//! This scanner returns structural declarations only. It does not validate
//! Python syntax; use the existing LR syntax-tree API for syntax trees and diagnostics.
//! Multiline non-triple f-strings and same-quote replacement expressions are unsupported.

use ironoak_abi as abi;

pub use abi::{PY_ASYNC_FUNCTION, PY_CLASS, PY_FUNCTION, PythonDeclaration};

/// Reusable storage for Python declaration indexing.
pub struct PythonIndexer {
    declarations: Vec<PythonDeclaration>,
    scopes: Vec<abi::PythonScope>,
}

impl PythonIndexer {
    /// Create an indexer with default declaration and nesting capacities.
    pub fn new() -> Self {
        Self::with_capacity(65_536, 16_384)
    }

    /// Create an indexer with fixed declaration and nesting capacities.
    pub fn with_capacity(declarations: u32, scopes: u32) -> Self {
        Self {
            declarations: vec![PythonDeclaration::default(); declarations as usize],
            scopes: vec![abi::PythonScope::default(); scopes as usize],
        }
    }

    /// Index declarations and return the initialized prefix of the reusable arena.
    ///
    /// The source must be valid UTF-8 and no larger than the 32-bit byte-offset
    /// limit. Strings are opaque to the scanner. The returned records borrow
    /// this indexer and remain valid until its next mutable use.
    /// Multiline non-triple f-strings and same-quote replacement expressions are unsupported.
    pub fn index(&mut self, source: &str) -> Result<&[PythonDeclaration], crate::Error> {
        if source.len() > u32::MAX as usize {
            return Err(crate::Error(
                "source exceeds the 32-bit byte-offset limit".into(),
            ));
        }
        let mut context = abi::PythonIndexContext {
            source: source.as_ptr(),
            source_len: source.len() as u64,
            declarations: self.declarations.as_mut_ptr(),
            capacity: self.declarations.len() as u32,
            count: 0,
            scopes: self.scopes.as_mut_ptr(),
            scope_capacity: self.scopes.len() as u32,
            status: abi::OK,
            error_byte: abi::NONE,
            reserved: 0,
        };
        // The context points to initialized, disjoint arenas and live UTF-8 bytes.
        let status = unsafe { abi::ironoak_python_index(&mut context) };
        if status != abi::OK {
            return Err(crate::Error(index_error(status, context.error_byte)));
        }
        let count = context.count as usize;
        if count > self.declarations.len() {
            return Err(crate::Error(
                "Python index returned an invalid record count".into(),
            ));
        }
        Ok(&self.declarations[..count])
    }
}

impl Default for PythonIndexer {
    fn default() -> Self {
        Self::new()
    }
}

fn index_error(status: u32, error_byte: u32) -> String {
    match status {
        abi::INVALID_ARGUMENT if error_byte != abi::NONE => {
            format!("invalid Python index input at byte {error_byte}")
        }
        abi::INVALID_ARGUMENT => "invalid Python index argument".into(),
        abi::NODE_CAPACITY => {
            "Python declaration arena exhausted; increase declaration capacity".into()
        }
        abi::STACK_CAPACITY => "Python scope arena exhausted; increase scope capacity".into(),
        abi::INVALID_TABLE => "invalid Python index grammar".into(),
        _ => "unknown Python index status".into(),
    }
}
