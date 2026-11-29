//! A proc-macro for [`semver::Version`]
//!
//! This crate contains macros to parse [`semver::Version`]s at compile-time.
//!
//! # Example
//!
//! ```
//! use semver::Version;
//! use semver_macro::{version, env_version};
//!
//! // parse from string literal
//! const FROM_LITERAL: Version = version!("0.1.0");
//!
//! // parse from environment variable
//! const FROM_ENV: Version = env_version!("CARGO_PKG_VERSION");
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
use proc_macro2::Span;
use proc_macro_error::{abort, proc_macro_error};
use quote::quote_spanned;
use semver::Version;
use syn::{parse_macro_input, LitStr};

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

    parse_and_emit(&input.value(), span)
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

    parse_and_emit(&input, span)
}

fn parse_and_emit(input: &str, span: Span) -> TokenStream {
    let version: Version = input.parse().unwrap_or_else(|e| abort!(span, "{}", e));
    emit(&version, span)
}

fn emit(version: &Version, span: Span) -> TokenStream {
    let major = version.major;
    let minor = version.minor;
    let patch = version.patch;
    let pre = &version.pre;
    let pre_quoted = if pre.is_empty() {
        quote_spanned!(span => ::semver::Prerelease::EMPTY)
    } else {
        let pre_str = pre.as_str();
        quote_spanned!(span => ::semver::Prerelease::new(#pre_str).expect("the parsed pre-release is not valid anymore"))
    };
    let build = &version.build;
    let build_quoted = if build.is_empty() {
        quote_spanned!(span => ::semver::BuildMetadata::EMPTY)
    } else {
        let build_str = build.as_str();
        quote_spanned!(span => ::semver::BuildMetadata::new(#build_str).expect("the parsed build-metadata is not valid anymore"))
    };

    quote_spanned! {
        span =>
        ::semver::Version {
            major: #major,
            minor: #minor,
            patch: #patch,
            pre: #pre_quoted,
            build: #build_quoted,
        }
    }
    .into()
}
