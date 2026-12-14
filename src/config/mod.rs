pub struct Config {
    pub path: String,
}

impl Config {
    pub fn new(args: &[String]) -> Result<Config, &str> {
        if args.len() < 2 {
            return Err("Please, define the path of the directory");
        }

        let path = &args[1];

        Ok(Config { path: path.to_string() })
    }
}

mod ignore_list;
pub use ignore_list::load_ignore_list;