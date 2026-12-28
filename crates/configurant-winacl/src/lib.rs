// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether accounts other than the owner may read or change an open file, on Windows (`docs/SECRET-SOURCES.md` 4b).
//! Empty on other systems.
#![cfg(windows)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{
    ERROR_SUCCESS, GENERIC_ALL, GENERIC_READ, GENERIC_WRITE, HANDLE, LocalFree,
};
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_FILE_OBJECT};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, CreateWellKnownSid, DACL_SECURITY_INFORMATION, EqualSid,
    GetAce, GetSidIdentifierAuthority, GetTokenInformation, INHERIT_ONLY_ACE,
    OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SECURITY_MAX_SID_SIZE, TOKEN_QUERY,
    TOKEN_USER, TokenUser, WELL_KNOWN_SID_TYPE, WinBuiltinAdministratorsSid,
    WinCreatorOwnerRightsSid, WinLocalSystemSid,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_APPEND_DATA, FILE_READ_DATA, FILE_WRITE_DATA, WRITE_DAC, WRITE_OWNER,
};
use windows_sys::Win32::System::SystemServices::{
    ACCESS_ALLOWED_ACE_TYPE, ACCESS_DENIED_ACE_TYPE, ACCESS_DENIED_CALLBACK_ACE_TYPE,
    ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE, ACCESS_DENIED_OBJECT_ACE_TYPE,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// The rights that let an account see the content, change it, or give itself either.
const ACCESS: u32 = FILE_READ_DATA
    | FILE_WRITE_DATA
    | FILE_APPEND_DATA
    | WRITE_DAC
    | WRITE_OWNER
    | GENERIC_READ
    | GENERIC_WRITE
    | GENERIC_ALL;

/// Whether `sid` names an app container or one of its capabilities (identifier authority 15). Such an entry
/// narrows what one account's sandboxed program may do; it never lets another account in.
///
/// # Safety
/// `sid` must point at a valid SID.
unsafe fn is_app_container(sid: PSID) -> bool {
    // SAFETY: the caller's SID is valid, so the authority pointer is inside it.
    let authority = unsafe { *GetSidIdentifierAuthority(sid) };
    authority.Value == [0, 0, 0, 0, 0, 15]
}

/// Room for any SID, aligned as one.
#[repr(C, align(4))]
struct SidBuffer([u8; SECURITY_MAX_SID_SIZE as usize]);

/// The security descriptor `GetSecurityInfo` allocates; the owner and list pointers point into it.
struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: the pointer came from `GetSecurityInfo`, which documents `LocalFree`, and is freed once.
        unsafe { LocalFree(self.0) };
    }
}

fn well_known(kind: WELL_KNOWN_SID_TYPE) -> io::Result<SidBuffer> {
    let mut sid = SidBuffer([0; SECURITY_MAX_SID_SIZE as usize]);
    let mut size = SECURITY_MAX_SID_SIZE;
    // SAFETY: the buffer is `size` bytes, the largest a SID can be.
    let ok = unsafe { CreateWellKnownSid(kind, null_mut(), sid.0.as_mut_ptr().cast(), &mut size) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(sid)
}

/// The current user's `TOKEN_USER`, in a buffer aligned for it.
fn current_user() -> io::Result<Vec<u64>> {
    let mut raw: HANDLE = null_mut();
    // SAFETY: the pseudo handle of this process is always valid; `raw` receives a handle we own.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `raw` is an open handle that nothing else closes.
    let token = unsafe { OwnedHandle::from_raw_handle(raw.cast()) };
    let mut size = 0;
    // SAFETY: a null buffer of size 0 asks for the size needed.
    unsafe {
        GetTokenInformation(
            token.as_raw_handle().cast(),
            TokenUser,
            null_mut(),
            0,
            &mut size,
        )
    };
    let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
    // SAFETY: the buffer holds at least `size` bytes.
    let ok = unsafe {
        GetTokenInformation(
            token.as_raw_handle().cast(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size,
            &mut size,
        )
    };
    if ok == 0 || buffer.is_empty() {
        return Err(io::Error::last_os_error());
    }
    Ok(buffer)
}

/// Whether an account other than the file's owner, the current user, `SYSTEM` or `Administrators` may read,
/// change or take over `file`. A file with no access list is open to everyone. An entry of a kind this does
/// not understand counts as access. `file` must have been opened with the right to read its permissions, as
/// `File::open` does.
pub fn others_have_access(file: &File) -> io::Result<bool> {
    let mut owner: PSID = null_mut();
    let mut list: *mut ACL = null_mut();
    let mut raw: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: the handle is open for the life of `file`; the out pointers are valid locals.
    let status = unsafe {
        GetSecurityInfo(
            file.as_raw_handle().cast(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            &mut list,
            null_mut(),
            &mut raw,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    // Keeps `owner` and `list` alive until the function returns.
    let _descriptor = Descriptor(raw);
    if list.is_null() {
        return Ok(true);
    }
    let user = current_user()?;
    // SAFETY: the buffer was filled as a `TOKEN_USER` and is aligned for it; its SID points into the buffer.
    let user_sid = unsafe { (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    let system = well_known(WinLocalSystemSid)?;
    let admins = well_known(WinBuiltinAdministratorsSid)?;
    let owner_rights = well_known(WinCreatorOwnerRightsSid)?;
    let allowed: [PSID; 5] = [
        owner,
        user_sid,
        system.0.as_ptr().cast_mut().cast(),
        admins.0.as_ptr().cast_mut().cast(),
        owner_rights.0.as_ptr().cast_mut().cast(),
    ];
    // SAFETY: `list` is the descriptor's access list, alive as long as `_descriptor`.
    let count = unsafe { (*list).AceCount };
    for index in 0..u32::from(count) {
        let mut ace: *mut c_void = null_mut();
        // SAFETY: `index` is below the list's entry count.
        if unsafe { GetAce(list, index, &mut ace) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: every entry begins with an `ACE_HEADER`.
        let header = unsafe { *ace.cast::<ACE_HEADER>() };
        if u32::from(header.AceFlags) & INHERIT_ONLY_ACE != 0 {
            continue;
        }
        match u32::from(header.AceType) {
            ACCESS_DENIED_ACE_TYPE
            | ACCESS_DENIED_OBJECT_ACE_TYPE
            | ACCESS_DENIED_CALLBACK_ACE_TYPE
            | ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE => {}
            ACCESS_ALLOWED_ACE_TYPE
                if usize::from(header.AceSize) >= size_of::<ACCESS_ALLOWED_ACE>() =>
            {
                let entry = ace.cast::<ACCESS_ALLOWED_ACE>();
                // SAFETY: the type says `ACCESS_ALLOWED_ACE` and the size covers it.
                let mask = unsafe { (*entry).Mask };
                if mask & ACCESS == 0 {
                    continue;
                }
                // SAFETY: the SID of this entry type starts at `SidStart`, inside the entry.
                let sid: PSID = unsafe { &raw mut (*entry).SidStart }.cast();
                // SAFETY: both are valid SIDs, alive for this call.
                let known = allowed.iter().any(|a| unsafe { EqualSid(*a, sid) } != 0);
                // SAFETY: as above.
                if !known && !unsafe { is_app_container(sid) } {
                    return Ok(true);
                }
            }
            _ => return Ok(true),
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows_sys::Win32::Security::Authorization::SetNamedSecurityInfoW;

    use std::ptr::null;

    use super::*;

    /// Give `path` no access list at all, which no command line tool here does.
    fn remove_the_list(path: &Path) {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: the name ends in a nul; a null list with `DACL_SECURITY_INFORMATION` is the "no list" case.
        let status = unsafe {
            SetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                null(),
                null(),
            )
        };
        assert_eq!(status, ERROR_SUCCESS);
    }

    #[test]
    fn a_file_with_no_access_list_is_open_to_everyone() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("s");
        std::fs::write(&path, "x").unwrap();
        // Only this user, whatever the temporary directory hands down.
        let me = format!(
            "{}\\{}:F",
            std::env::var("USERDOMAIN").unwrap(),
            std::env::var("USERNAME").unwrap()
        );
        let done = std::process::Command::new("icacls")
            .arg(&path)
            .args(["/inheritance:r", "/grant:r", &me])
            .output()
            .unwrap();
        assert!(done.status.success());
        let before = others_have_access(&File::open(&path).unwrap()).unwrap();
        remove_the_list(&path);
        assert!(others_have_access(&File::open(&path).unwrap()).unwrap());
        // Control: the same file was not reported before its list was removed.
        assert!(!before);
    }
}
