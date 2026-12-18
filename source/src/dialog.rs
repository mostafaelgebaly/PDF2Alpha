use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use windows::{
    Win32::{
        Foundation::{ERROR_CANCELLED, HWND},
        System::Com::*,
        UI::Shell::{Common::COMDLG_FILTERSPEC, *},
    },
    core::{HRESULT, PWSTR, w},
};
use windows_core::Result as WinResult;
// IFileDialog and IShellItem return task-allocated UTF-16 strings.
unsafe fn take_string(s: PWSTR) -> OsString {
    if s.is_null() {
        return OsString::new();
    }
    unsafe {
        let value = OsString::from_wide(s.as_wide());
        CoTaskMemFree(Some(s.0.cast()));
        value
    }
}

fn accepted(owner: HWND, picker: &IFileOpenDialog) -> WinResult<bool> {
    match unsafe { picker.Show(Some(owner)) } {
        Err(e) if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => Ok(false),
        result => result.map(|_| true),
    }
}

pub fn pick(owner: HWND, folder: bool) -> WinResult<Vec<PathBuf>> {
    unsafe {
        let picker: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        let opt = picker.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR;
        if folder {
            picker.SetTitle(w!("Choose an export location"))?;
            picker.SetOptions(opt | FOS_PICKFOLDERS)?;
            picker.SetOkButtonLabel(w!("Use this folder"))?;
        } else {
            picker.SetTitle(w!("Add PDF files"))?;
            picker.SetFileTypes(&[COMDLG_FILTERSPEC {
                pszName: w!("PDF documents"),
                pszSpec: w!("*.pdf"),
            }])?;
            picker.SetOptions(opt | FOS_FILEMUSTEXIST | FOS_ALLOWMULTISELECT)?;
            picker.SetOkButtonLabel(w!("Add PDFs"))?;
        }
        let mut paths = Vec::new();
        if accepted(owner, &picker)? {
            let selected = picker.GetResults()?;
            for i in 0..selected.GetCount()? {
                paths.push(
                    take_string(selected.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?).into(),
                );
            }
        }
        Ok(paths)
    }
}
