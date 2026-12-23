use std::io;

#[derive(Debug)]
pub enum ValidationErrorKind {
    AmountTooSmall{amount: f64},
    InvalidDate {provided: String, expected_format: String},
    SubcategoryNotFound {name: String},
    SubcategoryAlreadyExists {name: String},
    RecordNotFound {id: usize},
    SubcategoryHasRecords {name: String, count: usize},
    CannotDeleteMiscellaneous,
    CategoryImmutable {category: usize},
    InvalidCategoryName {name: String, reason: String},
    InvalidName {name: String, reason: String},
    InvalidAmount {reason: String},
    TrackerAlreadyInitialized,
    InvalidSubCommand {subcommand: String},
}

#[derive(Debug)]
pub enum CliError {
    FileNotFound(String),
    InvalidJson(String),
    ValidationError(ValidationErrorKind),
    PermissionDenied(String),
    CorruptedData{backup_restored: bool, timestamp: String},
    FileAlreadyExists,
    Other(String),
}

impl CliError {
    pub fn write_to(&self, writer: &mut impl std::io::Write) -> std::io::Result<()> {
        crate::output::write_error(self, &mut std::io::stderr())
    }
}

impl From<io::Error> for CliError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => CliError::FileNotFound(error.to_string()),
            io::ErrorKind::PermissionDenied => CliError::PermissionDenied(error.to_string()),
            io::ErrorKind::AlreadyExists => CliError::FileAlreadyExists,
            _ => CliError::Other(error.to_string()),
        }
    }
}

impl From<serde_json::Error> for CliError {
    fn from(error: serde_json::Error) -> Self {
        CliError::InvalidJson(error.to_string())
    }
}