use std::{io, path::Path};

pub fn install(source: impl AsRef<Path>, destination: impl AsRef<Path>) -> io::Result<()> {
    let source = source.as_ref();
    let destination = destination.as_ref();
    #[cfg(target_os = "macos")]
    {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        // Darwin copyfile(3) clones on the same volume and copies across
        // volumes. Keep each executable private and never replace a fixture.
        let from = CString::new(source.as_os_str().as_bytes())?;
        let to = CString::new(destination.as_os_str().as_bytes())?;
        let flags = libc::COPYFILE_CLONE | libc::COPYFILE_EXCL;
        if unsafe { libc::copyfile(from.as_ptr(), to.as_ptr(), std::ptr::null_mut(), flags) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        // Each fixture owns its permissions; chmod must not change the build
        // executable or another test. copy closes its writable handle here.
        std::fs::copy(source, destination)?;
        Ok(())
    }
}
