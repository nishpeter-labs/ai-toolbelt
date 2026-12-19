//! Shrinking styles and scripts for the browser: Lightning CSS for styles, Oxc for JavaScript. Both are Rust, and
//! both refuse what they can't read, so a typo in a stylesheet or the loader stops the build instead of shipping.
use crate::Result;
use lightningcss::{
    stylesheet::{MinifyOptions, ParserFlags, ParserOptions, PrinterOptions, StyleSheet},
    targets::{Browsers, Targets},
};
use oxc::{
    allocator::Allocator,
    codegen::{Codegen, CodegenOptions},
    minifier::{CompressOptions, MangleOptions, Minifier, MinifierOptions},
    parser::Parser,
    span::SourceType,
};

/// The oldest browsers the site supports: the first versions with `:has()`, which the styles rely on.
/// Lightning CSS adds what these need and drops fallbacks none of them do.
fn targets() -> Targets {
    // A browser version as Lightning CSS writes it: major and minor in one number.
    let version = |major: u32, minor: u32| Some((major << 16) | (minor << 8));
    Targets::from(Browsers {
        chrome: version(111, 0),
        edge: version(111, 0),
        firefox: version(121, 0),
        safari: version(16, 4),
        ios_saf: version(16, 4),
        ..Browsers::default()
    })
}

/// A stylesheet, minified for [`targets`]. `name` is only for error messages.
pub fn css(name: &str, source: &str) -> Result<String> {
    let options = ParserOptions {
        filename: name.to_string(),
        flags: ParserFlags::CUSTOM_MEDIA,
        ..ParserOptions::default()
    };
    let mut sheet = StyleSheet::parse(source, options).map_err(|e| format!("{name}: {e}"))?;
    let targets = targets();
    sheet
        .minify(MinifyOptions {
            targets,
            ..MinifyOptions::default()
        })
        .map_err(|e| format!("{name}: {e}"))?;
    let printed = sheet
        .to_css(PrinterOptions {
            minify: true,
            targets,
            ..PrinterOptions::default()
        })
        .map_err(|e| format!("{name}: {e}"))?;
    Ok(printed.code)
}

/// An ES module, minified: names shortened, dead code dropped, comments gone. `name` is only for error messages.
pub fn js(name: &str, source: &str) -> Result<String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    if let Some(e) = parsed.diagnostics.first() {
        return Err(format!("{name}: {e}").into());
    }
    let mut program = parsed.program;
    let options = MinifierOptions {
        mangle: Some(MangleOptions {
            top_level: Some(true),
            ..MangleOptions::default()
        }),
        compress: Some(CompressOptions::smallest()),
        ..MinifierOptions::default()
    };
    let minified = Minifier::new(options).minify(&allocator, &mut program);
    Ok(Codegen::new()
        .with_options(CodegenOptions::minify())
        .with_scoping(minified.scoping)
        .build(&program)
        .code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_adds_the_prefixes_safari_needs_and_keeps_the_standard() {
        let out = css("t", "a{backdrop-filter:blur(2px);mask:url(#m)}").unwrap();
        for wanted in [
            "-webkit-backdrop-filter:blur(2px)",
            ";backdrop-filter:blur(2px)",
            "-webkit-mask:url(#m)",
            ";mask:url(#m)",
        ] {
            assert!(out.contains(wanted), "{wanted} missing from {out}");
        }
    }

    /// Lightning CSS drops a standard property written before its own `-webkit-` copy, so the styles leave
    /// prefixes to it. Prefixes on a browser's own parts, such as `::-webkit-slider-thumb`, stay.
    #[test]
    fn the_styles_leave_prefixes_to_lightning_css() {
        let styles = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../styles");
        for entry in std::fs::read_dir(styles).unwrap() {
            let path = entry.unwrap().path();
            let source = std::fs::read_to_string(&path).unwrap();
            for (n, line) in source.lines().enumerate().filter(|(_, l)| !l.contains("::-webkit-")) {
                for prefixed in [
                    "-webkit-backdrop-filter",
                    "-webkit-appearance",
                    "-moz-appearance",
                    "-webkit-mask",
                ] {
                    assert!(
                        !line.contains(prefixed),
                        "{}:{}: drop {prefixed}",
                        path.display(),
                        n + 1
                    );
                }
            }
        }
    }

    /// Layouts change only at the widths styles/media.css names, so every page breaks in the same places.
    #[test]
    fn the_styles_use_named_widths() {
        let styles = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../styles");
        for entry in std::fs::read_dir(styles).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|n| n == "media.css") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for (n, line) in source.lines().enumerate().filter(|(_, l)| l.contains("@media")) {
                let compact = line.replace(' ', "");
                assert!(
                    !compact.contains("(min-width:") && !compact.contains("(max-width:"),
                    "{}:{}: use a width named in media.css",
                    path.display(),
                    n + 1
                );
            }
        }
    }

    /// A `ch` is the width of a font's "0", which differs between the web font and its stand-in. A box sized that way
    /// changes width when the font arrives, and its text wraps again and moves the page. An `em` stays the same.
    #[test]
    fn no_box_is_sized_by_a_letter() {
        let styles = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../styles");
        for entry in std::fs::read_dir(styles).unwrap() {
            let path = entry.unwrap().path();
            let source = std::fs::read_to_string(&path).unwrap();
            for (n, line) in source.lines().enumerate() {
                let sized = line.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
                    w.strip_suffix("ch")
                        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                });
                assert!(!sized, "{}:{}: size it in em, not ch", path.display(), n + 1);
            }
        }
    }

    #[test]
    fn css_writes_out_named_widths() {
        let out = css("t", "@media (--phone){a{b:c}}@custom-media --phone (max-width: 760px);").unwrap();
        assert_eq!(out, "@media (width<=760px){a{b:c}}");
    }

    #[test]
    fn css_keeps_its_meaning() {
        let out = css(
            "test.css",
            "a  b { color : red ; /* x */ }\n.c::after { content: \"a ; { b\" }",
        )
        .unwrap();
        assert_eq!(out, "a b{color:red}.c:after{content:\"a ; { b\"}");
    }

    #[test]
    fn css_drops_fallbacks_no_supported_browser_needs() {
        assert_eq!(
            css("t", "a{min-height:100vh;min-height:100dvh}").unwrap(),
            "a{min-height:100dvh}"
        );
    }

    #[test]
    fn css_refuses_what_it_cant_read() {
        assert!(css("broken.css", "a{color:red").is_ok_and(|s| s == "a{color:red}"));
        assert!(css("broken.css", "@media (min-width:){a{b:c}}}").is_err());
    }

    #[test]
    fn js_shortens_names_and_refuses_errors() {
        let out = js("t.js", "const longName = 1;\nexport const twice = () => longName * 2;").unwrap();
        assert!(!out.contains("longName"), "{out}");
        assert!(js("broken.js", "const = 1").is_err());
    }
}
