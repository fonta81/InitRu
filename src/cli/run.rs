use clap::Parser;

use super::args::Cli;
use super::commands::Commands;
use super::frameworks::{JavascriptFramework, PythonFramework};
use crate::make;
use crate::utils::general::InitError;

pub(super) fn run() {
    let cli = Cli::parse();

    let result: Result<(), InitError> = match cli.command {

    // commands of C
        Some(Commands::C {
             name 
            }) => make::c(&name, cli.git),

    // commands of Python 
        Some(Commands::Python {
                name: Some(name),
                framework: None,
            }) => make::python(&name, cli.git),
            Some(Commands::Python {
                name: None,
                framework: Some(PythonFramework::Django { name }),
            }) => make::django(&name, cli.git),
            Some(Commands::Python {
                name: None,
                framework: None,
            }) => Err(InitError::Validation(
                "Debe indicar un nombre de proyecto para Python.".to_string(),
            )),
            Some(Commands::Python {
                name: Some(_),
                framework: Some(_),
            }) => Err(InitError::Validation(
                "No combine un nombre de proyecto con un framework de Python.".to_string(),
            )),

    // Commands of Bash 
        Some(Commands::Bash {
                name 
            }) => make::bash(&name, cli.git),

    // Commands of Rust 
        Some(Commands::Rust {
                name 
            }) => make::rust(&name, cli.git),

    // commands of Javascript 
        Some(Commands::Javascript {
                name: Some(name),
                framework: None,
            }) => make::javascript(&name, cli.git),
            Some(Commands::Javascript {
                name: None,
                framework: Some(JavascriptFramework::React { name }),
            }) => make::react(&name, cli.git),
            Some(Commands::Javascript {
                name: None,
                framework: None,
            }) => Err(InitError::Validation(
                "Debe indicar un nombre de proyecto para JavaScript.".to_string(),
            )),
            Some(Commands::Javascript {
                name: Some(_),
                framework: Some(_),
            }) => Err(InitError::Validation(
                "No combine un nombre de proyecto con un framework de JavaScript.".to_string(),
            )),

    // commands of Typescript 
        Some(Commands::Typescript {
            name 
            }) => make::typescript(&name, cli.git),

    // commands of Golang 
        Some(Commands::Golang {
            name 
            }) => make::golang(&name, cli.git),

    // commands of PHP
        Some(Commands::Php {
            name
            }) => make::php(&name, cli.git),

    // None
        None => {
            println!("run -h for help");
            Ok(())
        }
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
