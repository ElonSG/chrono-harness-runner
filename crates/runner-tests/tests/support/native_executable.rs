#![allow(unexpected_cfgs)]
#[cfg(all(not(verus_keep_ghost), target_os = "macos"))]
use chrono_harness::verus;
#[cfg(not(verus_keep_ghost))]
use std::{io, path::Path};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(any(verus_keep_ghost, target_os = "macos"))]
verus! {
fn private_copy<E, F>(clone_flag: u32, exclusive: u32, copy: &F) -> (out: Result<(), E>)
    where F: Fn(u32) -> Result<(), E>,
    requires copy.requires((clone_flag | exclusive,)),
    ensures copy.ensures((clone_flag | exclusive,), out),
{
    copy(clone_flag | exclusive)
}
}

#[cfg(not(verus_keep_ghost))]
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
        private_copy(libc::COPYFILE_CLONE, libc::COPYFILE_EXCL, &|flags| {
            if unsafe { libc::copyfile(from.as_ptr(), to.as_ptr(), std::ptr::null_mut(), flags) }
                != 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        // Each fixture owns its permissions; chmod must not change the build
        // executable or another test. copy closes its writable handle here.
        std::fs::copy(source, destination)?;
        Ok(())
    }
}
