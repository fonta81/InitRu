use super::frameworks::{JavascriptFramework, PythonFramework};

#[derive(clap::Subcommand)]
pub(super) enum Commands {
// commands of C    
    C {
        name: String,
    },

// commands of pyhton
    #[command(visible_alias = "py")]
    Python {
        name: Option<String>,
        #[command(subcommand)]
        framework: Option<PythonFramework>,
    },

// commands of Bash 
    #[command(visible_alias = "sh")]
    Bash {
        name: String,
    },

// commands of Rust 
    #[command(visible_alias = "rs")]
    Rust {
        name: String,
    },

// commands of Javascript 
    #[command(visible_alias = "js")]
    Javascript {
        name: Option<String>,
        #[command(subcommand)]
        framework: Option<JavascriptFramework>,
    },

// commands of Typescript 
    #[command(visible_alias = "ty")]
    Typescript {
        name: String,
    },

// commands of Golang 
    #[command(visible_alias = "go")]
    Golang {
        name: String,
    },

// commands of Php 
    #[command(visible_alias = "ph")]
    Php {
        name: String,
    },
}
