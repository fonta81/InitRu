use super::frameworks::{JavascriptFramework, PythonFramework};

#[derive(clap::Subcommand)]
pub(super) enum Commands {
    C {
        name: String,
    },

    #[command(visible_alias = "py")]
    Python {
        name: Option<String>,
        #[command(subcommand)]
        framework: Option<PythonFramework>,
    },

    #[command(visible_alias = "sh")]
    Bash {
        name: String,
    },

    #[command(visible_alias = "rs")]
    Rust {
        name: String,
    },

    #[command(visible_alias = "js")]
    Javascript {
        name: Option<String>,
        #[command(subcommand)]
        framework: Option<JavascriptFramework>,
    },

    #[command(visible_alias = "ty")]
    Typescript {
        name: String,
    },

    #[command(visible_alias = "go")]
    Golang {
        name: String,
    },

    #[command(visible_alias = "ph")]
    Php {
        name: String,
    },
}
