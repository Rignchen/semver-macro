use proc_macro::TokenStream;
use proc_macro2::Span;
use proc_macro_error::abort;
use quote::quote_spanned;
use semver::Version;

pub fn parse_and_emit(input: &str, span: Span) -> TokenStream {
    let version: Version = input.parse().unwrap_or_else(|e| abort!(span, "{}", e));

    if !version.pre.is_empty() {
        abort!(span, "Version can't have a pre-release identifier.");
    }
    if !version.build.is_empty() {
        abort!(span, "Version can't have a build metadata identifier.");
    }

    emit(&version, span)
}

fn emit(version: &Version, span: Span) -> TokenStream {
    let major = version.major;
    let minor = version.minor;
    let patch = version.patch;

    quote_spanned! {
        span =>
        ::semver::Version {
            major: #major,
            minor: #minor,
            patch: #patch,
            pre: ::semver::Prerelease::EMPTY,
            build: ::semver::BuildMetadata::EMPTY,
        }
    }
    .into()
}
