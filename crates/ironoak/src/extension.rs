use crate::{Error, GrammarRef, Language};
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

    // On macOS, omitting RTLD_LOCAL defaults to RTLD_GLOBAL (0x8).
    // Use RTLD_NOW | RTLD_LOCAL explicitly on every Unix platform.
    #[cfg(target_vendor = "apple")]
    const DLOPEN_FLAGS: c_int = 0x2 | 0x4; // RTLD_NOW | RTLD_LOCAL
    #[cfg(not(target_vendor = "apple"))]
    const DLOPEN_FLAGS: c_int = 0x2; // RTLD_NOW | RTLD_LOCAL (0)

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
        NonNull::new(unsafe { dlopen(path.as_ptr(), DLOPEN_FLAGS) }).ok_or_else(last_error)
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

    const LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR: u32 = 0x0000_0100;
    const LOAD_LIBRARY_SEARCH_DEFAULT_DIRS: u32 = 0x0000_1000;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(path: *const u16) -> *mut c_void;
        fn LoadLibraryExW(path: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
        fn GetLastError() -> u32;
    }

    pub unsafe fn open(path: &Path) -> Result<NonNull<c_void>, Error> {
        let resolved = path.canonicalize().ok();
        let target = resolved.as_deref().unwrap_or(path);
        let mut wide: Vec<u16> = target.as_os_str().encode_wide().collect();
        if wide.contains(&0) {
            return Err(Error("extension path contains a NUL byte".into()));
        }
        wide.push(0);
        let handle = if target.is_absolute() {
            let flags = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS;
            let h = unsafe { LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), flags) };
            if h.is_null() {
                unsafe { LoadLibraryW(wide.as_ptr()) }
            } else {
                h
            }
        } else {
            unsafe { LoadLibraryW(wide.as_ptr()) }
        };
        NonNull::new(handle).ok_or_else(last_error)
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

enum ExtensionGrammar {
    V1(NonNull<Grammar>),
    V2(NonNull<ModeGrammar>),
    V3(NonNull<ContextGrammar>),
    V4(NonNull<AmbiguityGrammar>),
    V5(NonNull<PrefixGrammar>),
}

struct HandleGuard(Option<NonNull<c_void>>);

impl HandleGuard {
    fn into_inner(mut self) -> NonNull<c_void> {
        self.0.take().expect("handle guard already consumed")
    }
}

impl Drop for HandleGuard {
    fn drop(&mut self) {
        if let Some(handle) = self.0.take() {
            unsafe { sys::close(handle) };
        }
    }
}

/// Owns a native grammar extension. Language borrows prevent early unloading.
pub struct Extension {
    handle: NonNull<c_void>,
    grammar: ExtensionGrammar,
    has_context_actions: bool,
}

impl Extension {
    /// Load an ABI5, ABI4, ABI3, ABI2, or ABI1 native grammar export.
    ///
    /// # Safety
    /// The library is trusted native code. Its export must return an immutable,
    /// ABI-compatible grammar. Tables must remain valid until library unloading.
    pub unsafe fn load(path: impl AsRef<Path>) -> Result<Self, Error> {
        let handle = unsafe { sys::open(path.as_ref()) }?;
        let guard = HandleGuard(Some(handle));

        let prefix_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v5") };
        if !prefix_symbol.is_null() {
            let entry: unsafe extern "C" fn() -> *const PrefixGrammar =
                unsafe { std::mem::transmute(prefix_symbol) };
            let ptr = unsafe { entry() };
            let descriptor = NonNull::new(ptr.cast_mut())
                .filter(|p| p.as_ptr().is_aligned())
                .ok_or_else(|| {
                    Error("extension returned a null or misaligned prefix grammar".into())
                })?;
            let validated = unsafe { Language::from_prefix_raw(descriptor.as_ref()) }?;
            return Ok(Self {
                handle: guard.into_inner(),
                grammar: ExtensionGrammar::V5(descriptor),
                has_context_actions: validated.has_context_actions,
            });
        }

        let ambiguity_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v4") };
        if !ambiguity_symbol.is_null() {
            let entry: unsafe extern "C" fn() -> *const AmbiguityGrammar =
                unsafe { std::mem::transmute(ambiguity_symbol) };
            let ptr = unsafe { entry() };
            let descriptor = NonNull::new(ptr.cast_mut())
                .filter(|p| p.as_ptr().is_aligned())
                .ok_or_else(|| {
                    Error("extension returned a null or misaligned ambiguity grammar".into())
                })?;
            let validated = unsafe { Language::from_ambiguity_raw(descriptor.as_ref()) }?;
            return Ok(Self {
                handle: guard.into_inner(),
                grammar: ExtensionGrammar::V4(descriptor),
                has_context_actions: validated.has_context_actions,
            });
        }

        let context_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v3") };
        if !context_symbol.is_null() {
            let entry: unsafe extern "C" fn() -> *const ContextGrammar =
                unsafe { std::mem::transmute(context_symbol) };
            let ptr = unsafe { entry() };
            let descriptor = NonNull::new(ptr.cast_mut())
                .filter(|p| p.as_ptr().is_aligned())
                .ok_or_else(|| {
                    Error("extension returned a null or misaligned context grammar".into())
                })?;
            let validated = unsafe { Language::from_context_raw(descriptor.as_ref()) }?;
            return Ok(Self {
                handle: guard.into_inner(),
                grammar: ExtensionGrammar::V3(descriptor),
                has_context_actions: validated.has_context_actions,
            });
        }

        let mode_symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v2") };
        if !mode_symbol.is_null() {
            let entry: unsafe extern "C" fn() -> *const ModeGrammar =
                unsafe { std::mem::transmute(mode_symbol) };
            let ptr = unsafe { entry() };
            let descriptor = NonNull::new(ptr.cast_mut())
                .filter(|p| p.as_ptr().is_aligned())
                .ok_or_else(|| {
                    Error("extension returned a null or misaligned mode grammar".into())
                })?;
            let validated = unsafe { Language::from_mode_raw(descriptor.as_ref()) }?;
            return Ok(Self {
                handle: guard.into_inner(),
                grammar: ExtensionGrammar::V2(descriptor),
                has_context_actions: validated.has_context_actions,
            });
        }

        let symbol = unsafe { sys::symbol(handle, c"ironoak_grammar_v1") };
        if symbol.is_null() {
            return Err(Error(
                "extension does not export any ironoak_grammar_v1..v5 symbol".into(),
            ));
        }
        let entry: unsafe extern "C" fn() -> *const Grammar =
            unsafe { std::mem::transmute(symbol) };
        let ptr = unsafe { entry() };
        let descriptor = NonNull::new(ptr.cast_mut())
            .filter(|p| p.as_ptr().is_aligned())
            .ok_or_else(|| Error("extension returned a null or misaligned grammar".into()))?;
        let validated = unsafe { Language::from_raw(descriptor.as_ref()) }?;
        Ok(Self {
            handle: guard.into_inner(),
            grammar: ExtensionGrammar::V1(descriptor),
            has_context_actions: validated.has_context_actions,
        })
    }

    pub fn language(&self) -> Language<'_> {
        // Loading validated the tables. This borrow keeps the library loaded.
        let grammar = match self.grammar {
            ExtensionGrammar::V1(ptr) => GrammarRef::V1(unsafe { ptr.as_ref() }),
            ExtensionGrammar::V2(ptr) => GrammarRef::V2(unsafe { ptr.as_ref() }),
            ExtensionGrammar::V3(ptr) => GrammarRef::V3(unsafe { ptr.as_ref() }),
            ExtensionGrammar::V4(ptr) => GrammarRef::V4(unsafe { ptr.as_ref() }),
            ExtensionGrammar::V5(ptr) => GrammarRef::V5(unsafe { ptr.as_ref() }),
        };
        Language {
            grammar,
            has_context_actions: self.has_context_actions,
            fast_tables: None,
        }
    }
}

impl Drop for Extension {
    fn drop(&mut self) {
        unsafe { sys::close(self.handle) };
    }
}
