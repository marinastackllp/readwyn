//! Readwyn: the form of a path that the shell of Windows reads.

/// `SanitizedPath` removes the prefix `\\?\` of a drive only, and the shell refuses `\\?\UNC\`.
pub(crate) fn shell_path(canonical: String) -> String {
    match canonical.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => canonical,
    }
}

#[cfg(test)]
mod readwyn_shell_path_tests {
    use super::shell_path;

    #[test]
    fn a_folder_on_a_share_loses_the_verbatim_prefix() {
        assert_eq!(
            shell_path(r"\\?\UNC\nas\notes\Highlights".to_owned()),
            r"\\nas\notes\Highlights"
        );
    }

    #[test]
    fn a_folder_on_a_drive_stays() {
        for folder in [r"C:\Users\reader\Documents", r"\\nas\notes"] {
            assert_eq!(shell_path(folder.to_owned()), folder);
        }
    }
}
