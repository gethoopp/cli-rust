use std::ffi::CString;
use std::os::raw::c_char;
use crate::models::surah_models::QuranService;

#[no_mangle]
pub extern "C" fn quran_init() -> *mut QuranService {
    let service = QuranService::new();
    Box::into_raw(Box::new(service))
}

#[no_mangle]
pub unsafe extern "C" fn quran_free(ptr: *mut QuranService) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

#[no_mangle]
pub unsafe extern "C" fn get_surah(ptr: *mut QuranService, surah: u32) -> *mut c_char {
    let service = &*ptr;
    let runtime = tokio::runtime::Runtime::new().unwrap();

    let result = runtime.block_on(service.get_surah(surah));

    match result {
        Ok(response) => {
            let json = serde_json::to_string(&response.data).unwrap_or_default();
            CString::new(json).unwrap_or_default().into_raw()
        }
        Err(_) => CString::new("{\"error\":\"failed\"}")
            .unwrap_or_default()
            .into_raw(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn get_ayah(ptr: *mut QuranService, surah: u32, ayah: u32) -> *mut c_char {
    let service = &*ptr;
    let runtime = tokio::runtime::Runtime::new().unwrap();

    let result = runtime.block_on(service.get_ayah(surah, ayah));

    match result {
        Ok(response) => {
            let json = serde_json::to_string(&response.data).unwrap_or_default();
            CString::new(json).unwrap_or_default().into_raw()
        }
        Err(_) => CString::new("{\"error\":\"failed\"}")
            .unwrap_or_default()
            .into_raw(),
    }
}


#[no_mangle]
pub unsafe extern "C" fn c_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        std::mem::drop(CString::from_raw(ptr));
    }
}
