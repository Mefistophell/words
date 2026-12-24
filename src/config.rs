#[derive(Default)]
pub struct Config {
    pub language: String,
    pub action: String,
    pub query: Option<String>,
    pub limit: usize,
    pub new: bool,
    pub hard: bool,
    pub reverse: bool,
}

impl Config {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, &'static str> {
        let language = args.next().ok_or("Missing dictionary name")?;
        if language.is_empty() || language.contains(['/', '\\']) || language.starts_with('-') {
            return Err("Invalid dictionary name");
        }
        let mut config = Self {
            language,
            limit: 20,
            ..Self::default()
        };
        let mut has_limit = false;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--limit" => {
                    has_limit = true;
                    config.limit = args
                        .next()
                        .and_then(|v| v.parse().ok())
                        .filter(|n| *n > 0)
                        .ok_or("Expected a positive limit")?
                }
                "--new" => config.new = true,
                "--hard" => config.hard = true,
                "--reverse" => config.reverse = true,
                "get" | "add" | "find" | "stats" if config.action.is_empty() => config.action = arg,
                _ if config.action == "find" && config.query.is_none() && !arg.starts_with('-') => {
                    config.query = Some(arg)
                }
                _ => return Err("Unexpected argument. See words --help"),
            }
        }
        if config.new && config.hard {
            return Err("Choose --new or --hard");
        }
        if !matches!(config.action.as_str(), "" | "get")
            && (config.new || config.hard || config.reverse || has_limit)
        {
            return Err("Practice options require get or the default action");
        }
        Ok(config)
    }
}
