use crate::{Error, Language};
use ironoak_abi::{AmbiguityGrammar, ContextGrammar, Grammar, ModeGrammar, PrefixGrammar};
use std::{
    ffi::{CStr, c_char, c_void},
    path::Path,
    ptr::NonNull,
};

#[cfg(unix)]
mod sys {
    use super::*;
    use std::{
        ffi::{CString, c_int},
        os::unix::ffi::OsStrExt,
    };

    #[cfg_attr(target_os = "linux", link(name = "dl"))]
    unsafe extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
        fn dlerror() -> *const c_char;
    }

    pub unsafe fn open(path: &Path) -> Result<NonNull<c_void>, Error> {
        let path = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| Error("extension path contains a NUL byte".into()))?;
        NonNull::new(unsafe { dlopen(path.as_ptr(), 2) }).ok_or_else(last_error)
    }

    pub unsafe fn symbol(handle: NonNull<c_void>, name: &CStr) -> *mut c_void {
        unsafe { dlerror() };
        unsafe { dlsym(handle.as_ptr(), name.as_ptr()) }
    }

    pub unsafe fn close(handle: NonNull<c_void>) {
        unsafe { dlclose(handle.as_ptr()) };
    }

    pub fn last_error() -> Error {
        let message = unsafe { dlerror() };
        Error(if message.is_null() {
            "dynamic loader failed without an error message".into()
        } else {
            unsafe { CStr::from_ptr(message) }
                .to_string_lossy()
                .into_owned()
        })
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(path: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
        fn GetLastError() -> u32;
    }

    pub unsafe fn open(path: &Path) -> Result<NonNull<c_void>, Error> {
        let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        if wide.contains(&0) {
            return Err(Error("extension path contains a NUL byte".into()));
        }
        wide.push(0);
        NonNull::new(unsafe { LoadLibraryW(wide.as_ptr()) }).ok_or_else(last_error)
    }

    pub unsafe fn symbol(handle: NonNull<c_void>, name: &CStr) -> *mut c_void {
        unsafe { GetProcAddress(handle.as_ptr(), name.as_ptr()) }
    }

    pub unsafe fn close(handle: NonNull<c_void>) {
        unsafe { FreeLibrary(handle.as_ptr()) };
    }

    pub fn last_error() -> Error {
        let code = unsafe { GetLastError() };
        Error(format!("Windows dynamic loader failed (error code {code})"))
    }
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
        let handle = unsafe { sys::open(path.as_ref()) }?;
        let result = (|| {
            let prefix_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v5") };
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
            let ambiguity_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v4") };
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
            let context_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v3") };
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
            let mode_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v2") };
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
            let symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v1") };
            if symbol.is_null() {
                return Err(sys::last_error());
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
            unsafe { sys::close(handle) };
        }
        result
    }

    pub fn language(&self) -> Language<'_> {
        // Loading validated the tables. This borrow keeps the library loaded.
        Language {
            grammar: unsafe { self.grammar.as_ref() },
            context: self.context.map(|ptr| unsafe { ptr.as_ref() }),
            has_context_actions: self.context.is_some(),
            fast_tables: None,
        }
    }
}

impl Drop for Extension {
    fn drop(&mut self) {
        unsafe { sys::close(self.handle) };
    }
}
