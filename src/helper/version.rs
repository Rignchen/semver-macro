use proc_macro::TokenStream;
use proc_macro2::Span;
use proc_macro_error::abort;
use quote::quote_spanned;
use semver::Version;

pub fn parse_and_emit(input: &str, span: Span) -> TokenStream {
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
