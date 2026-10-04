//! Shared, platform-neutral types for the Kadivox application shell.

/// Describes the intentionally minimal state exposed by the initial shell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FoundationStatus {
    /// Product label shown by the shell.
    pub product_name: &'static str,
}

impl FoundationStatus {
    /// Returns the identity used by the initial application shell.
    pub const fn running() -> Self {
        Self {
            product_name: "Kadivox",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FoundationStatus;

    #[test]
    fn running_status_uses_product_name() {
        assert_eq!(FoundationStatus::running().product_name, "Kadivox");
    }
}
