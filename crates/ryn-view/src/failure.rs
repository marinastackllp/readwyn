use ryn_api::ApiError;

/// `text` gives the sentence that says what was not done, and the reason after it.
pub(crate) fn not_done(text: impl FnOnce(&str) -> String) -> impl FnOnce(ApiError) -> ApiError {
    |error| ApiError {
        message: text(&error.message),
        ..error
    }
}

#[cfg(test)]
#[path = "failure_tests.rs"]
mod tests;
