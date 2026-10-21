use crate::client::ClientError;

/// An error to report to the user, with an optional hint on how to fix it.
pub(crate) struct Failure {
    pub(crate) code: String,
    pub(crate) message: String,
    pub(crate) hint: Option<String>,
}

impl Failure {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Failure {
            code: code.into(),
            message: message.into(),
            hint: None,
        }
    }

    pub(crate) fn hint_if(mut self, code: &str, hint: &str) -> Self {
        if self.code == code {
            self.hint = Some(hint.into());
        }
        self
    }
}

impl From<ClientError> for Failure {
    fn from(err: ClientError) -> Self {
        Failure::new(err.code(), err.to_string())
    }
}

impl From<nudo_core::Error> for Failure {
    fn from(err: nudo_core::Error) -> Self {
        Failure::new(err.code(), err.to_string())
    }
}

pub(crate) type Result<T> = std::result::Result<T, Failure>;
