//! A proc-macro for [`semver::Version`]
//!
//! This crate contains macros to parse [`semver::Version`]s at compile-time.
//!
//! # Example
//!
//! ```
//! use semver::{Version, VersionReq};
//! use semver_macro::{version, env_version, version_req};
//!
//! // parse from string literal
//! const FROM_LITERAL: Version = version!("0.1.0");
//!
//! // parse from environment variable
//! const FROM_ENV: Version = env_version!("CARGO_PKG_VERSION");
//!
//! // test with VersionReq
//! let REQ: VersionReq = version_req!(">0.0.5, <1.0.0");
//! assert!(REQ.matches(&FROM_LITERAL));
//! ```
//!
//! Note that pre-release and build metadata are checked at build time but still
//! re-parsed at runtime when provided, they therefore cannot be stored as const
//!
//! ```compile_fail
//! use semver::Version;
//! use semver_macro::version;
//! // fail due to const usage
//! const FROM_LITERAL: Version = version!("0.1.0-alpha");
//! ```
//! ```
//! use semver_macro::version;
//! let from_literal = version!("0.1.0-alpha");
//! ```
//! ```compile_fail
//! use semver_macro::version;
//! let from_literal = version!("0.1.0-invalid_pre_release");
//! ```
//! ```compile_fail
//! use semver_macro::version;
//! let from_literal = version!("0.1.0-alpha+invalid_build_metadata");
//! ```

use proc_macro::TokenStream;
use proc_macro_error::{abort, proc_macro_error};
use syn::{parse_macro_input, LitStr};

mod helper;

/// Macro that parses a [`semver::Version`] from string and outputs it as a
/// constant expression when possible (no pre-release or build-metadata)
///
/// # Example
///
/// ```
/// use semver::Version;
/// use semver_macro::version;
///
/// const MY_VERSION: Version = version!("0.1.0");
/// let my_pre_version: Version = version!("0.1.0-alpha");
/// let my_pre_version_with_build_meta: Version = version!("0.1.0-alpha+test");
/// ```
#[proc_macro_error]
#[proc_macro]
pub fn version(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let span = input.span();

    helper::version::parse_and_emit(&input.value(), span)
}

/// Macro that parses a [`semver::Version`] from an environment variable and
/// outputs it as a constant expression when possible (no pre-release or
/// build-metadata)
///
/// # Example
///
/// ```
/// use semver::Version;
/// use semver_macro::env_version;
///
/// const MY_VERSION: Version = env_version!("CARGO_PKG_VERSION");
/// ```
#[proc_macro_error]
#[proc_macro]
pub fn env_version(input: proc_macro::TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let span = input.span();

    let input = std::env::var(input.value()).unwrap_or_else(|e| abort!(span, "{}", e));

    helper::version::parse_and_emit(&input, span)
}

/// Macro that parses a [`semver::VersionReq`] from string at build time
///
/// # Example
///
/// ```
/// use semver::{Version, VersionReq};
/// use semver_macro::version_req;
///
/// let MY_VERSION_REQ: VersionReq = version_req!("^1.0.0");
/// assert!(MY_VERSION_REQ.matches(&Version::new(1,1,0)));
/// ```
#[proc_macro_error]
#[proc_macro]
pub fn version_req(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let span = input.span();

    helper::version_req::parse_and_emit(&input.value(), span)
}
