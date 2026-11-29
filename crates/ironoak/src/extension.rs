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

trait ExportDescriptor: Sized {
    const SYMBOL: &'static CStr;
    const LABEL: &'static str;

    fn wrap(ptr: NonNull<Self>) -> ExtensionGrammar;

    /// # Safety
    /// All ABI table pointers inside `self` must be valid for reads for the borrow lifetime.
    unsafe fn validate(&self) -> Result<Language<'_>, Error>;
}

macro_rules! impl_export_descriptor {
    ($ty:ty, $sym:literal, $label:literal, $variant:ident, $validate:path) => {
        impl ExportDescriptor for $ty {
            const SYMBOL: &'static CStr = $sym;
            const LABEL: &'static str = $label;

            fn wrap(ptr: NonNull<Self>) -> ExtensionGrammar {
                ExtensionGrammar::$variant(ptr)
            }

            unsafe fn validate(&self) -> Result<Language<'_>, Error> {
                unsafe { $validate(self) }
            }
        }
    };
}

impl_export_descriptor!(
    PrefixGrammar,
    c"ironoak_grammar_v5",
    "prefix grammar",
    V5,
    Language::from_prefix_raw
);
impl_export_descriptor!(
    AmbiguityGrammar,
    c"ironoak_grammar_v4",
    "ambiguity grammar",
    V4,
    Language::from_ambiguity_raw
);
impl_export_descriptor!(
    ContextGrammar,
    c"ironoak_grammar_v3",
    "context grammar",
    V3,
    Language::from_context_raw
);
impl_export_descriptor!(
    ModeGrammar,
    c"ironoak_grammar_v2",
    "mode grammar",
    V2,
    Language::from_mode_raw
);
impl_export_descriptor!(
    Grammar,
    c"ironoak_grammar_v1",
    "grammar",
    V1,
    Language::from_raw
);

/// Looks up an optional `ironoak_grammar_v*` export, invokes it, verifies alignment,
/// and validates its ABI descriptor.
///
/// # Safety
/// `handle` must be an open library handle whose `T::SYMBOL` export (if present)
/// has signature `unsafe extern "C" fn() -> *const T` and returns an immutable
/// descriptor valid until `handle` is closed.
unsafe fn try_load_export<T: ExportDescriptor>(
    handle: NonNull<c_void>,
) -> Result<Option<(ExtensionGrammar, bool)>, Error> {
    let symbol = unsafe { sys::symbol(handle, T::SYMBOL) };
    if symbol.is_null() {
        return Ok(None);
    }
    let ptr = unsafe {
        let entry: unsafe extern "C" fn() -> *const T = std::mem::transmute(symbol);
        entry()
    };
    let descriptor = NonNull::new(ptr.cast_mut())
        .filter(|p| p.as_ptr().is_aligned())
        .ok_or_else(|| {
            Error(format!(
                "extension returned a null or misaligned {}",
                T::LABEL
            ))
        })?;
    let validated = unsafe { descriptor.as_ref().validate() }?;
    Ok(Some((T::wrap(descriptor), validated.has_context_actions)))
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

        // SAFETY: Caller guarantees the library exports valid ABI descriptors for its lifetime.
        let (grammar, has_context_actions) = unsafe {
            if let Some(found) = try_load_export::<PrefixGrammar>(handle)? {
                found
            } else if let Some(found) = try_load_export::<AmbiguityGrammar>(handle)? {
                found
            } else if let Some(found) = try_load_export::<ContextGrammar>(handle)? {
                found
            } else if let Some(found) = try_load_export::<ModeGrammar>(handle)? {
                found
            } else if let Some(found) = try_load_export::<Grammar>(handle)? {
                found
            } else {
                return Err(Error(
                    "extension does not export any ironoak_grammar_v1..v5 symbol".into(),
                ));
            }
        };

        Ok(Self {
            handle: guard.into_inner(),
            grammar,
            has_context_actions,
        })
    }

    pub fn language(&self) -> Language<'_> {
        // SAFETY: Loading validated the tables; borrowing `self` keeps the library loaded.
        let grammar = unsafe {
            match self.grammar {
                ExtensionGrammar::V1(ptr) => GrammarRef::V1(ptr.as_ref()),
                ExtensionGrammar::V2(ptr) => GrammarRef::V2(ptr.as_ref()),
                ExtensionGrammar::V3(ptr) => GrammarRef::V3(ptr.as_ref()),
                ExtensionGrammar::V4(ptr) => GrammarRef::V4(ptr.as_ref()),
                ExtensionGrammar::V5(ptr) => GrammarRef::V5(ptr.as_ref()),
            }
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
