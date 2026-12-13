//! The DXIL validator in `dxil.dll` (`IDxcValidator`), for the offline
//! batch. Translated shaders do not need it: they carry the
//! container hash we compute (`container::hash`).
//!
//! The DLL is found at the absolute path in `LARP_DXIL` if set, then in
//! the newest Windows SDK's `bin\<version>\x64`, the executable directory,
//! or System32.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::NonNull;

use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_APPLICATION_DIR, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
    LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

type Hresult = i32;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const CLSID_DXC_VALIDATOR: Guid = Guid(
    0x8ca3_e215,
    0xf728,
    0x4cf3,
    [0x8c, 0xdd, 0x88, 0xaf, 0x91, 0x75, 0x87, 0xa1],
);
const IID_IDXC_VALIDATOR: Guid = Guid(
    0xa6e8_2bd2,
    0x1fd7,
    0x4826,
    [0x98, 0x11, 0x28, 0x57, 0xe7, 0x97, 0xf4, 0x9a],
);
/// `DxcValidatorFlags_InPlaceEdit`: sign the container we pass.
const IN_PLACE_EDIT: u32 = 1;

type CreateInstance =
    unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> Hresult;

/// COM object: a pointer to a table of method pointers.
type Object = *mut *const usize;

unsafe fn method<F: Copy>(obj: Object, slot: usize) -> F {
    // SAFETY: the caller names a slot of the object's interface.
    unsafe { std::mem::transmute_copy(&*(*obj).add(slot)) }
}

struct Module(HMODULE);

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this owns a successful LoadLibraryExW reference.
        unsafe { FreeLibrary(self.0) };
    }
}

struct ComObject(NonNull<*const usize>);

impl ComObject {
    /// Takes ownership of a non-null COM output reference.
    unsafe fn from_out(object: Object) -> Option<Self> {
        NonNull::new(object).map(Self)
    }

    fn as_ptr(&self) -> Object {
        self.0.as_ptr()
    }
}

impl Drop for ComObject {
    fn drop(&mut self) {
        let object = self.as_ptr();
        // SAFETY: slot 2 of every COM interface is Release. We own one reference.
        unsafe { method::<unsafe extern "system" fn(Object) -> u32>(object, 2)(object) };
    }
}

/// An `IDxcBlob` over our bytes: QueryInterface, AddRef, Release,
/// GetBufferPointer, GetBufferSize. Lives on the caller's stack.
#[repr(C)]
struct Blob {
    vtable: *const BlobVtable,
    data: *mut u8,
    len: usize,
}

/// IUnknown and IDxcBlob, as raw GUID bytes.
const IUNKNOWN: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0xc0, 0, 0, 0, 0, 0, 0, 0x46];
const IDXC_BLOB: [u8; 16] = [
    0x08, 0xfb, 0xa5, 0x8b, 0x95, 0x51, 0xe2, 0x40, 0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02,
];

unsafe extern "system" fn blob_qi(
    this: *mut Blob,
    iid: *const [u8; 16],
    out: *mut *mut c_void,
) -> Hresult {
    // SAFETY: the validator passes valid pointers.
    unsafe {
        if *iid == IUNKNOWN || *iid == IDXC_BLOB {
            *out = this.cast();
            0
        } else {
            *out = std::ptr::null_mut();
            0x8000_4002_u32 as i32 // E_NOINTERFACE
        }
    }
}
unsafe extern "system" fn blob_ref(_: *mut Blob) -> u32 {
    1
}
unsafe extern "system" fn blob_ptr(this: *mut Blob) -> *mut u8 {
    // SAFETY: `this` is our blob.
    unsafe { (*this).data }
}
unsafe extern "system" fn blob_len(this: *mut Blob) -> usize {
    // SAFETY: `this` is our blob.
    unsafe { (*this).len }
}

#[repr(C)]
struct BlobVtable {
    qi: unsafe extern "system" fn(*mut Blob, *const [u8; 16], *mut *mut c_void) -> Hresult,
    add_ref: unsafe extern "system" fn(*mut Blob) -> u32,
    release: unsafe extern "system" fn(*mut Blob) -> u32,
    ptr: unsafe extern "system" fn(*mut Blob) -> *mut u8,
    len: unsafe extern "system" fn(*mut Blob) -> usize,
}

static BLOB_VTABLE: BlobVtable = BlobVtable {
    qi: blob_qi,
    add_ref: blob_ref,
    release: blob_ref,
    ptr: blob_ptr,
    len: blob_len,
};

pub struct Validator {
    // Fields drop in declaration order. Release the COM object before unloading its code.
    object: ComObject,
    _module: Module,
}

// SAFETY: the validator object is free-threaded (DXC's validator has no
// thread affinity); calls are serialised by `&mut self`.
unsafe impl Send for Validator {}

impl Validator {
    /// Where `dxil.dll` is looked for.
    pub fn default_path() -> Option<PathBuf> {
        if let Some(p) = std::env::var_os("LARP_DXIL") {
            return Some(p.into());
        }
        let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut versions: Vec<PathBuf> = std::fs::read_dir(&kits)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path().join(r"x64\dxil.dll"))
            .filter(|p| p.exists())
            .collect();
        versions.sort();
        versions.pop()
    }

    /// Loads an explicitly selected validator or searches the executable directory and System32.
    pub fn load(path: Option<&std::path::Path>) -> Result<Self, String> {
        let (mut name, search): (Vec<u16>, _) = if let Some(path) = path {
            if !path.is_absolute() {
                return Err("LARP_DXIL must select a validator by absolute path".into());
            }
            (
                path.as_os_str().encode_wide().collect(),
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        } else {
            (
                "dxil.dll".encode_utf16().collect(),
                LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        if name.contains(&0) {
            return Err("DXIL validator path contains an embedded NUL".into());
        }
        name.push(0);
        // SAFETY: plain Win32 calls with a NUL-terminated name.
        unsafe {
            let module = LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), search);
            if module.is_null() {
                return Err(format!(
                    "cannot load {}",
                    String::from_utf16_lossy(&name[..name.len() - 1])
                ));
            }
            let module = Module(module);
            let create = GetProcAddress(module.0, c"DxcCreateInstance".as_ptr().cast())
                .ok_or("dxil.dll lacks DxcCreateInstance")?;
            let create: CreateInstance = std::mem::transmute(create);
            let mut object = std::ptr::null_mut();
            let hr = create(&CLSID_DXC_VALIDATOR, &IID_IDXC_VALIDATOR, &mut object);
            let object = ComObject::from_out(object.cast())
                .filter(|_| hr >= 0)
                .ok_or_else(|| format!("DxcCreateInstance(validator) failed: {hr:#x}"))?;
            Ok(Validator {
                object,
                _module: module,
            })
        }
    }

    /// Validates `container` and signs it in place; the error text if it
    /// is rejected.
    pub fn validate(&mut self, container: &mut [u8]) -> Result<(), String> {
        let mut blob = Blob {
            vtable: &BLOB_VTABLE,
            data: container.as_mut_ptr(),
            len: container.len(),
        };
        // SAFETY: IDxcValidator::Validate (slot 3) with our blob; then
        // IDxcOperationResult GetStatus (3) and GetErrorBuffer (5), and
        // IDxcBlob GetBufferPointer (3) / GetBufferSize (4).
        unsafe {
            let object = self.object.as_ptr();
            let mut result: Object = std::ptr::null_mut();
            let validate: unsafe extern "system" fn(Object, *mut Blob, u32, *mut Object) -> Hresult =
                method(object, 3);
            let hr = validate(object, &mut blob, IN_PLACE_EDIT, &mut result);
            let result = ComObject::from_out(result)
                .filter(|_| hr >= 0)
                .ok_or_else(|| format!("Validate failed: {hr:#x}"))?;
            let mut status = 0;
            let get_status: unsafe extern "system" fn(Object, *mut Hresult) -> Hresult =
                method(result.as_ptr(), 3);
            let status_hr = get_status(result.as_ptr(), &mut status);
            if status_hr < 0 {
                return Err(format!("GetStatus failed: {status_hr:#x}"));
            }
            if status >= 0 {
                return Ok(());
            }

            let get_errors: unsafe extern "system" fn(Object, *mut Object) -> Hresult =
                method(result.as_ptr(), 5);
            let mut errors: Object = std::ptr::null_mut();
            let hr = get_errors(result.as_ptr(), &mut errors);
            if let Some(errors) = ComObject::from_out(errors).filter(|_| hr >= 0) {
                let errors = errors.as_ptr();
                let ptr: unsafe extern "system" fn(Object) -> *const u8 = method(errors, 3);
                let len: unsafe extern "system" fn(Object) -> usize = method(errors, 4);
                let text = error_text(ptr(errors), len(errors));
                if !text.is_empty() {
                    return Err(text);
                }
            }
            Err(format!("rejected ({status:#x})"))
        }
    }
}

/// The caller must keep a non-null, nonempty buffer of this length alive until it is copied.
unsafe fn error_text(ptr: *const u8, len: usize) -> String {
    if ptr.is_null() || len == 0 || len > isize::MAX as usize {
        return String::new();
    }
    // SAFETY: the caller supplies the buffer of a still-owned IDxcBlob reference.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    String::from_utf8_lossy(bytes)
        .trim_end_matches('\0')
        .trim()
        .into()
}

#[cfg(test)]
mod tests {
    use super::{ComObject, Object, Validator, error_text};

    #[test]
    fn releases_an_owned_interface_returned_with_a_failure() {
        #[repr(C)]
        struct Interface {
            vtable: *const usize,
            releases: u32,
        }

        unsafe extern "system" fn release(object: Object) -> u32 {
            // SAFETY: the fixture passes a live Interface pointer as its COM object.
            let interface = unsafe { &mut *object.cast::<Interface>() };
            interface.releases += 1;
            0
        }

        let vtable = [0, 0, release as *const () as usize];
        let mut interface = Interface {
            vtable: vtable.as_ptr(),
            releases: 0,
        };
        let failed = -1;
        // SAFETY: the fixture supplies one owned reference with a live vtable and Release slot.
        let object = unsafe { ComObject::from_out((&raw mut interface).cast()) }
            .filter(|_| failed >= 0);
        assert!(object.is_none());
        assert_eq!(interface.releases, 1);
    }

    #[test]
    fn error_text_handles_empty_and_null_buffers() {
        let message = b" validator error \0";
        // SAFETY: only the supplied message has a non-null pointer and valid nonzero length.
        unsafe {
            assert_eq!(error_text(std::ptr::null(), 0), "");
            assert_eq!(error_text(std::ptr::null(), 4), "");
            assert_eq!(error_text(message.as_ptr(), message.len()), "validator error");
        }
    }

    #[test]
    fn rejects_a_relative_validator_path_before_loading() {
        let result = Validator::load(Some(std::path::Path::new("dxil.dll")));
        assert_eq!(
            result.err().as_deref(),
            Some("LARP_DXIL must select a validator by absolute path")
        );
    }
}
