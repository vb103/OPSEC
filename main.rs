use core::ptr::NonNull;
use wdk_sys::{
    HANDLE, KAPC_STATE, NTSTATUS, PEPROCESS, PVOID, SIZE_T,
    STATUS_ACCESS_VIOLATION, STATUS_NOT_FOUND, STATUS_SUCCESS,
};

struct ProcessRef(NonNull<core::ffi::c_void>); // 包装 PEPROCESS

impl ProcessRef {
    fn lookup(pid: HANDLE) -> Result<Self, NTSTATUS> {
        let mut process: PEPROCESS = core::ptr::null_mut();
        let status = unsafe { PsLookupProcessByProcessId(pid, &mut process) };
        if status < 0 {
            return Err(STATUS_NOT_FOUND);
        }
        NonNull::new(process.cast())
            .map(Self)
            .ok_or(STATUS_NOT_FOUND)
    }

    fn as_peprocess(&self) -> PEPROCESS {
        self.0.as_ptr().cast()
    }
}

impl Drop for ProcessRef {
    fn drop(&mut self) {
        unsafe { ObDereferenceObject(self.0.as_ptr()) };
    }
}

struct ProcessAttach<'a> {
    process: &'a ProcessRef,
    apc: KAPC_STATE,
}

impl<'a> ProcessAttach<'a> {
    fn attach(process: &'a ProcessRef) -> Self {
        let mut apc = unsafe { core::mem::zeroed::<KAPC_STATE>() };
        unsafe { KeStackAttachProcess(process.as_peprocess(), &mut apc) };
        Self { process, apc }
    }
}

impl Drop for ProcessAttach<'_> {
    fn drop(&mut self) {
        unsafe { KeUnstackDetachProcess(&mut self.apc) };
    }
}
