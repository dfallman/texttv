use clap::builder::styling::{AnsiColor, Effects, Styles};
use clap::{Parser, ValueEnum};
use serde::Deserialize;

/// Help-output styling. Default clap styling uses bold+underline for headers
/// like "Usage:" / "Options:"; we strip the underline and recolour the
/// headers blue. Error is bold red.
const HELP_STYLES: Styles = Styles::styled()
    .header(AnsiColor::Blue.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::Blue.on_default().effects(Effects::BOLD))
    .literal(AnsiColor::Cyan.on_default().effects(Effects::BOLD))
    .placeholder(AnsiColor::Cyan.on_default())
    .error(AnsiColor::Red.on_default().effects(Effects::BOLD))
    .valid(AnsiColor::Green.on_default())
    .invalid(AnsiColor::Yellow.on_default());

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// Let viuer pick the best protocol available.
    Auto,
    /// Force Kitty graphics protocol.
    Kitty,
    /// Force iTerm2 inline-image protocol.
    Iterm,
    /// Force Unicode half-block fallback.
    Blocks,
    /// The default: reconstruct the original 40-col teletext layout
    /// with per-cell colors.
    Teletext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    /// Default: scrape svt.se/text-tv/<PAGE>.
    Svt,
    /// Use the third-party JSON proxy at api.texttv.nu.
    TexttvNu,
}

/// Render size for image modes (auto/kitty/iterm/blocks). Ignored in teletext
/// mode, where the page is always 41 cells wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Size {
    /// 30 cells wide.
    Tiny,
    /// 45 cells wide.
    Small,
    /// 60 cells wide. The default.
    Medium,
    /// 90 cells wide.
    Large,
    /// 120 cells wide.
    Xl,
    /// Fill the terminal width.
    Full,
}

impl Size {
    /// Resolve to a cell-width using the current terminal size when needed.
    /// `term_cols` is the detected terminal width (0 if undetectable).
    pub fn to_width(self, term_cols: u32) -> u32 {
        match self {
            Self::Tiny => 30,
            Self::Small => 45,
            Self::Medium => 60,
            Self::Large => 90,
            Self::Xl => 120,
            Self::Full => {
                if term_cols == 0 {
                    200
                } else {
                    term_cols.clamp(1, 4000)
                }
            }
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "texttv",
    version,
    about = "Render SVT Text-TV pages in the terminal",
    styles = HELP_STYLES,
)]
pub struct Args {
    /// Page number in 100..=999. Omit with --list, --interactive, or
    /// bare `texttv` (which also enters interactive mode at page 100).
    #[arg(value_parser = parse_page)]
    pub page: Option<u16>,

    /// Rendering mode. If unset, picks `auto` on terminals with a native
    /// graphics protocol (Kitty, Ghostty, WezTerm, iTerm2) and `teletext`
    /// everywhere else (Apple Terminal, Alacritty, Windows Terminal, etc.).
    #[arg(long, value_enum)]
    pub mode: Option<Mode>,

    /// Render size for image modes. Ignored in teletext mode.
    #[arg(long, value_enum)]
    pub size: Option<Size>,

    /// Data source. Defaults to texttv-nu for teletext mode (rich color),
    /// svt for image modes. Override only for debugging or to fall back when
    /// the preferred source is unreachable.
    #[arg(long, value_enum)]
    pub source: Option<Source>,

    /// Strip ANSI color and the right-edge frame; produces plain mono output.
    #[arg(long)]
    pub no_color: bool,

    /// Print the well-known section index and exit.
    #[arg(long)]
    pub list: bool,

    /// Launch the interactive page browser (same as running bare
    /// `texttv`). Type 3 digits to jump; ↑↓ to move between links; ←→
    /// for page ±1 (or to cycle subpages when on a multi-page selector);
    /// Enter or Space to follow; q or Esc to quit. Starts at page 100
    /// unless an explicit PAGE is also given. Forces teletext rendering;
    /// `--mode` and `--source` are ignored.
    #[arg(short = 'i', long)]
    pub interactive: bool,

    /// Print the detected rendering protocol to stderr before drawing.
    #[arg(long)]
    pub debug_protocol: bool,

    /// Emit per-phase timing traces on stderr. Useful for performance
    /// debugging. Can also be enabled via `verbose: true` in the config
    /// file or `TEXTTV_TIMINGS=1` in the environment.
    #[arg(short, long)]
    pub verbose: bool,

    /// Suppress the blank-row padding above and below the rendered page.
    /// Padding is on by default; set `padding: false` in the config file
    /// or pass this flag to turn it off.
    #[arg(long)]
    pub no_padding: bool,
}

fn parse_page(s: &str) -> Result<u16, String> {
    let n: u16 = s
        .parse()
        .map_err(|_| format!("'{s}' is not a number; PAGE must be 100..=999"))?;
    if !(100..=999).contains(&n) {
        return Err(format!("PAGE must be in 100..=999, got {n}"));
    }
    Ok(n)
}

pub const SECTIONS: &[(u16, &str)] = &[
    (100, "Innehåll / Nyheter"),
    (104, "Inrikes"),
    (130, "Utrikes"),
    (200, "Ekonomi"),
    (300, "Sport"),
    (377, "Tippstips"),
    (400, "Vädret"),
    (500, "TV-tablå"),
    (600, "Kultur & Nöje"),
    (700, "Konsument"),
    (800, "Programinfo"),
    (888, "Text-TV-information"),
];

pub fn print_sections(out: &mut dyn std::io::Write, color: bool) -> std::io::Result<()> {
    use owo_colors::OwoColorize;
    if color {
        writeln!(out, "{}", "SVT Text-TV:".blue().bold())?;
        for (page, name) in SECTIONS {
            let n = format!("{page:>3}");
            writeln!(out, "  {}  {name}", n.white())?;
        }
    } else {
        writeln!(out, "SVT Text-TV:")?;
        for (page, name) in SECTIONS {
            writeln!(out, "  {page:>3}  {name}")?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_valid_page() {
        let args = Args::try_parse_from(["texttv", "300"]).expect("should parse");
        assert_eq!(args.page, Some(300));
        assert_eq!(args.mode, None);
    }

    #[test]
    fn rejects_page_below_100() {
        let err = Args::try_parse_from(["texttv", "42"]).unwrap_err();
        assert!(err.to_string().contains("100"), "msg = {err}");
    }

    #[test]
    fn rejects_page_above_999() {
        let err = Args::try_parse_from(["texttv", "1000"]).unwrap_err();
        assert!(err.to_string().contains("999"), "msg = {err}");
    }

    #[test]
    fn parses_mode_flag() {
        let args = Args::try_parse_from(["texttv", "300", "--mode", "blocks"]).expect("parse");
        assert_eq!(args.mode, Some(Mode::Blocks));
    }

    #[test]
    fn list_flag_makes_page_optional() {
        let args = Args::try_parse_from(["texttv", "--list"]).expect("parse");
        assert!(args.list);
        assert!(args.page.is_none());
    }

    #[test]
    fn bare_invocation_is_allowed() {
        // Bare `texttv` is valid: main.rs interprets a missing page as
        // an interactive-mode entry.
        let args = Args::try_parse_from(["texttv"]).expect("parse");
        assert_eq!(args.page, None);
        assert!(!args.interactive);
        assert!(!args.list);
    }

    #[test]
    fn parses_short_interactive_flag() {
        let args = Args::try_parse_from(["texttv", "-i"]).expect("parse");
        assert!(args.interactive);
        assert_eq!(args.page, None);
    }

    #[test]
    fn parses_long_interactive_flag() {
        let args = Args::try_parse_from(["texttv", "--interactive"]).expect("parse");
        assert!(args.interactive);
    }

    #[test]
    fn interactive_with_explicit_page() {
        let args = Args::try_parse_from(["texttv", "-i", "300"]).expect("parse");
        assert!(args.interactive);
        assert_eq!(args.page, Some(300));
    }

    #[test]
    fn print_sections_writes_known_entries() {
        let mut buf = Vec::new();
        print_sections(&mut buf, false).expect("write");
        let out = String::from_utf8(buf).expect("utf8");
        assert!(out.contains("100  Innehåll"));
        assert!(out.contains("300  Sport"));
        // No ANSI escapes in the no-color path.
        assert!(!out.contains('\x1b'));
    }

    #[test]
    fn print_sections_with_color_emits_ansi() {
        let mut buf = Vec::new();
        print_sections(&mut buf, true).expect("write");
        let out = String::from_utf8(buf).expect("utf8");
        // Bold + blue on header, white on each page number.
        assert!(out.contains("\x1b["), "expected ANSI escapes");
        assert!(out.contains("SVT Text-TV:"));
    }
}
