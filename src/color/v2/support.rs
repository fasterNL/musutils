use std::io::IsTerminal;

fn env_allows_color() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if let Some(v) = std::env::var_os("CLICOLOR")
        && v == "0"
    {
        return false;
    }
    if let Some(term) = std::env::var_os("TERM")
        && term == "dumb"
    {
        return false;
    }
    true
}

pub fn color_supported() -> bool {
    env_allows_color() && std::io::stdout().is_terminal()
}

pub fn color_supported_stderr() -> bool {
    env_allows_color() && std::io::stderr().is_terminal()
}
