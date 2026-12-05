use clap::Subcommand;

#[derive(Subcommand)]
pub(super) enum PythonFramework {
    #[command(visible_alias = "dj")]
    Django { name: String },
}

#[derive(Subcommand)]
pub(super) enum JavascriptFramework {
    #[command(visible_alias = "rt")]
    React { name: String },
}
