//! Sous Windows, la clé du serveur réservée à l'utilisateur qui le fait tourner (sous Linux : 0600, `identity.rs`) :
//! une DACL protégée d'une seule entrée, posée sur le fichier vide avant d'y écrire la clé. Les administrateurs du PC
//! peuvent toujours en reprendre possession, la limite de Windows pour tout fichier privé.

use std::io;
use std::os::windows::io::AsRawHandle;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::Authorization::{SE_FILE_OBJECT, SetSecurityInfo};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, ACL_REVISION, AddAccessAllowedAce, DACL_SECURITY_INFORMATION, GetLengthSid,
    GetTokenInformation, InitializeAcl, PROTECTED_DACL_SECURITY_INFORMATION, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{FILE_ALL_ACCESS, FILE_GENERIC_WRITE, WRITE_DAC};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Les droits à demander en ouvrant le fichier à réserver : l'écriture, et le droit de changer sa liste de droits.
pub(crate) const ACCESS_AT_CREATION: u32 = FILE_GENERIC_WRITE | WRITE_DAC;

/// Un handle à fermer quand on le lâche.
struct Closed(HANDLE);

impl Drop for Closed {
    fn drop(&mut self) {
        // SAFETY: le handle vient d'OpenProcessToken, il est valide et n'est fermé qu'ici.
        unsafe { CloseHandle(self.0) };
    }
}

/// Le SID de l'utilisateur du processus, dans un tampon aligné (le `TOKEN_USER` d'abord, le SID ensuite).
pub(crate) struct User(Vec<u64>);

impl User {
    pub(crate) fn from_process() -> io::Result<User> {
        let mut token: HANDLE = std::ptr::null_mut();
        // SAFETY: GetCurrentProcess rend un pseudo-handle toujours valide ; `token` reçoit un handle, fermé par
        // `Closed`.
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let _closed = Closed(token);
        let mut size = 0u32;
        // SAFETY: un premier appel sans tampon, pour connaître la taille (il échoue en la donnant).
        unsafe { GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut size) };
        if size == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        // SAFETY: le tampon fait au moins `size` octets, aligné pour TOKEN_USER.
        if unsafe { GetTokenInformation(token, TokenUser, buffer.as_mut_ptr().cast(), size, &mut size) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(User(buffer))
    }

    /// Le SID, valide tant que `self` vit.
    pub(crate) fn sid(&self) -> *mut core::ffi::c_void {
        // SAFETY: le tampon porte un TOKEN_USER rempli par GetTokenInformation ; son SID pointe dans le même tampon.
        unsafe { (*(self.0.as_ptr() as *const TOKEN_USER)).User.Sid }
    }
}

/// Réserve ce fichier à l'utilisateur du processus. Le fichier doit être ouvert avec [`ACCESS_AT_CREATION`].
pub(crate) fn reserve(file: &std::fs::File) -> io::Result<()> {
    let user = User::from_process()?;
    let sid = user.sid();
    // SAFETY: `sid` est un SID valide (vérifié par Windows en le remplissant).
    let sid_length = unsafe { GetLengthSid(sid) } as usize;
    let size = size_of::<ACL>() + size_of::<ACCESS_ALLOWED_ACE>() - size_of::<u32>() + sid_length;
    let mut buffer = vec![0u64; size.div_ceil(8)];
    let list = buffer.as_mut_ptr() as *mut ACL;
    // SAFETY: le tampon fait au moins `size` octets, aligné ; la liste a la place d'une entrée pour ce SID.
    unsafe {
        if InitializeAcl(list, size as u32, ACL_REVISION) == 0 {
            return Err(io::Error::last_os_error());
        }
        if AddAccessAllowedAce(list, ACL_REVISION, FILE_ALL_ACCESS, sid) == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    let what = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
    // SAFETY: le handle du fichier est ouvert (avec WRITE_DAC), la liste est bien formée et vit jusqu'au retour.
    let error = unsafe {
        SetSecurityInfo(
            file.as_raw_handle() as HANDLE,
            SE_FILE_OBJECT,
            what,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            list,
            std::ptr::null(),
        )
    };
    if error != 0 {
        return Err(io::Error::from_raw_os_error(error as i32));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::{HLOCAL, LocalFree};
    use windows_sys::Win32::Security::Authorization::GetSecurityInfo;
    use windows_sys::Win32::Security::{
        ACL_SIZE_INFORMATION, AclSizeInformation, EqualSid, GetAce, GetAclInformation, GetSecurityDescriptorControl,
        PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED,
    };

    /// La liste de droits du fichier : protégée (rien d'hérité), et ses entrées, chacune vraie si elle est pour
    /// l'utilisateur du processus.
    pub(crate) fn file_list(path: &std::path::Path) -> (bool, Vec<bool>) {
        let file = std::fs::File::open(path).unwrap();
        let user = User::from_process().unwrap();
        let mut list: *mut ACL = std::ptr::null_mut();
        let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        // SAFETY: le handle est ouvert en lecture (READ_CONTROL compris) ; Windows alloue le descripteur, libéré plus
        // bas.
        let error = unsafe {
            GetSecurityInfo(
                file.as_raw_handle() as HANDLE,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut list,
                std::ptr::null_mut(),
                &mut descriptor,
            )
        };
        assert_eq!(error, 0);
        let (mut control, mut revision) = (0u16, 0u32);
        let mut infos = ACL_SIZE_INFORMATION::default();
        let mut inputs = Vec::new();
        // SAFETY: le descripteur et la liste viennent de GetSecurityInfo et vivent jusqu'à LocalFree.
        unsafe {
            assert_ne!(GetSecurityDescriptorControl(descriptor, &mut control, &mut revision), 0);
            let size = size_of::<ACL_SIZE_INFORMATION>() as u32;
            let infos_ptr = (&mut infos as *mut ACL_SIZE_INFORMATION).cast();
            assert_ne!(GetAclInformation(list, infos_ptr, size, AclSizeInformation), 0);
            for i in 0..infos.AceCount {
                let mut input: *mut core::ffi::c_void = std::ptr::null_mut();
                assert_ne!(GetAce(list, i, &mut input), 0);
                let sid = std::ptr::addr_of!((*(input as *const ACCESS_ALLOWED_ACE)).SidStart).cast_mut().cast();
                inputs.push(EqualSid(sid, user.sid()) != 0);
            }
            LocalFree(descriptor as HLOCAL);
        }
        (control & SE_DACL_PROTECTED != 0, inputs)
    }
}
