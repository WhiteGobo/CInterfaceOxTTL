use std::os::raw::{c_char, c_uchar, c_void};

unsafe extern "C" {
    //pub unsafe fn fprintf_as_n3(FILE*, const char*, size_t);
    pub unsafe fn normalize_as_n3(input: *const c_uchar, length: usize) -> *mut c_char;
    pub unsafe fn free(x: *mut c_char);
}
