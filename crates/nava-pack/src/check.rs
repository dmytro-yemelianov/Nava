//! What an editor says of the sources as they are, whether they build or not.

use crate::{build_from_files, Diagnostic, PackError, PackFiles, Report};

/// The report of `files`; what keeps them from being built is its error.
pub fn check_files(files: &PackFiles) -> Report {
    let refused = |error| Report {
        errors: vec![error],
        warnings: vec![],
    };
    match build_from_files(files) {
        Ok((_, report)) | Err(PackError::Invalid(report)) => report,
        Err(PackError::Resolve(d)) => refused(d),
        Err(e) => refused(Diagnostic {
            file: "pack".into(),
            entry: String::new(),
            field: None,
            message: e.to_string(),
        }),
    }
}
