use crate::{Error, Language};
use asast_abi::{AmbiguityGrammar, ContextGrammar, Grammar, ModeGrammar, PrefixGrammar};
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    os::unix::ffi::OsStrExt,
    path::Path,
    ptr::NonNull,
};

#[cfg_attr(target_os = "linux", link(name = "dl"))]
unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
    fn dlerror() -> *const c_char;
}

/// Owns a native grammar extension. Language borrows prevent early unloading.
pub struct Extension {
    handle: NonNull<c_void>,
    grammar: NonNull<Grammar>,
    context: Option<NonNull<ContextGrammar>>,
}

impl Extension {
    /// Load an ABI5, ABI4, ABI3, ABI2, or ABI1 native grammar export.
    ///
    /// # Safety
    /// The library is trusted native code. Its export must return an immutable,
    /// ABI-compatible grammar. Tables must remain valid until library unloading.
    pub unsafe fn load(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = CString::new(path.as_ref().as_os_str().as_bytes())
            .map_err(|_| Error("extension path contains a NUL byte".into()))?;
        let handle = NonNull::new(unsafe { dlopen(path.as_ptr(), 2) }).ok_or_else(loader_error)?;
        let result = (|| {
            unsafe { dlerror() };
            let prefix_symbol = unsafe { dlsym(handle.as_ptr(), c"asast_grammar_v5".as_ptr()) };
            if !prefix_symbol.is_null() {
                let entry: unsafe extern "C" fn() -> *const PrefixGrammar =
                    unsafe { std::mem::transmute(prefix_symbol) };
                let descriptor = NonNull::new(unsafe { entry() }.cast_mut())
                    .ok_or_else(|| Error("extension returned a null prefix grammar".into()))?;
                unsafe { Language::from_prefix_raw(descriptor.as_ref()) }?;
                let context = NonNull::from(unsafe { &descriptor.as_ref().ambiguity.context });
                return Ok(Self {
                    handle,
                    grammar: descriptor.cast(),
                    context: Some(context),
                });
            }
            unsafe { dlerror() };
            let ambiguity_symbol = unsafe { dlsym(handle.as_ptr(), c"asast_grammar_v4".as_ptr()) };
            if !ambiguity_symbol.is_null() {
                let entry: unsafe extern "C" fn() -> *const AmbiguityGrammar =
                    unsafe { std::mem::transmute(ambiguity_symbol) };
                let descriptor = NonNull::new(unsafe { entry() }.cast_mut())
                    .ok_or_else(|| Error("extension returned a null ambiguity grammar".into()))?;
                unsafe { Language::from_ambiguity_raw(descriptor.as_ref()) }?;
                let context = NonNull::from(unsafe { &descriptor.as_ref().context });
                return Ok(Self {
                    handle,
                    grammar: descriptor.cast(),
                    context: Some(context),
                });
            }
            unsafe { dlerror() };
            let context_symbol = unsafe { dlsym(handle.as_ptr(), c"asast_grammar_v3".as_ptr()) };
            if !context_symbol.is_null() {
                let entry: unsafe extern "C" fn() -> *const ContextGrammar =
                    unsafe { std::mem::transmute(context_symbol) };
                let descriptor = NonNull::new(unsafe { entry() }.cast_mut())
                    .ok_or_else(|| Error("extension returned a null context grammar".into()))?;
                unsafe { Language::from_context_raw(descriptor.as_ref()) }?;
                return Ok(Self {
                    handle,
                    grammar: descriptor.cast(),
                    context: Some(descriptor),
                });
            }
            unsafe { dlerror() };
            let mode_symbol = unsafe { dlsym(handle.as_ptr(), c"asast_grammar_v2".as_ptr()) };
            if !mode_symbol.is_null() {
                let entry: unsafe extern "C" fn() -> *const ModeGrammar =
                    unsafe { std::mem::transmute(mode_symbol) };
                let descriptor = NonNull::new(unsafe { entry() }.cast_mut())
                    .ok_or_else(|| Error("extension returned a null mode grammar".into()))?;
                unsafe { Language::from_mode_raw(descriptor.as_ref()) }?;
                return Ok(Self {
                    handle,
                    grammar: descriptor.cast(),
                    context: None,
                });
            }
            unsafe { dlerror() };
            let symbol = unsafe { dlsym(handle.as_ptr(), c"asast_grammar_v1".as_ptr()) };
            if symbol.is_null() {
                return Err(loader_error());
            }
            let entry: unsafe extern "C" fn() -> *const Grammar =
                unsafe { std::mem::transmute(symbol) };
            let grammar = NonNull::new(unsafe { entry() }.cast_mut())
                .ok_or_else(|| Error("extension returned a null grammar".into()))?;
            unsafe { Language::from_raw(grammar.as_ref()) }?;
            Ok(Self {
                handle,
                grammar,
                context: None,
            })
        })();
        if result.is_err() {
            unsafe { dlclose(handle.as_ptr()) };
        }
        result
    }

    pub fn language(&self) -> Language<'_> {
        // Loading validated the tables. This borrow keeps the library loaded.
        Language {
            grammar: unsafe { self.grammar.as_ref() },
            context: self.context.map(|ptr| unsafe { ptr.as_ref() }),
        }
    }
}

impl Drop for Extension {
    fn drop(&mut self) {
        unsafe { dlclose(self.handle.as_ptr()) };
    }
}

fn loader_error() -> Error {
    let message = unsafe { dlerror() };
    Error(if message.is_null() {
        "dynamic loader failed without an error message".into()
    } else {
        unsafe { CStr::from_ptr(message) }
            .to_string_lossy()
            .into_owned()
    })
}
