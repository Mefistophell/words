#[derive(Default)]
pub struct Config {
    pub dictionaries: Vec<String>,
    pub action: String,
    pub query: Option<String>,
    pub limit: usize,
    pub new: bool,
    pub hard: bool,
    pub reverse: bool,
}

impl Config {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, &'static str> {
        let mut dictionaries: Vec<String> = Vec::new();
        let names = args.next().ok_or("Missing dictionary name")?;
        for name in names.split(',').map(str::trim) {
            if name.is_empty()
                || name.starts_with('-')
                || name == "."
                || name == ".."
                || name.contains(['/', '\\', ':'])
                || name.chars().any(char::is_control)
            {
                return Err("Invalid dictionary name. Try sv or sv,sv_mine");
            }
            if !dictionaries
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(name))
            {
                dictionaries.push(name.to_owned());
            }
        }
        let mut config = Self {
            dictionaries,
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
        if config.action == "add" && config.dictionaries.len() != 1 {
            return Err("Choose one dictionary to add to, e.g. words sv_mine add");
        }
        Ok(config)
    }
}
