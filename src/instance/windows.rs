//! Instância única no Windows, por um mutex nomeado.

use windows_sys::{
    w,
    Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE},
        System::Threading::CreateMutexW,
    },
};

pub struct InstanceGuard(HANDLE);

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub fn acquire_single_instance() -> InstanceGuard {
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, w!("Teclado Helena")) };
    let error = unsafe { GetLastError() };

    assert!(
        !handle.is_null(),
        "failed to create the single-instance mutex"
    );
    let instance = InstanceGuard(handle);
    assert!(
        error != ERROR_ALREADY_EXISTS,
        "another Teclado Helena instance is already running"
    );
    instance
}
