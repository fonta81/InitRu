use crate::utils::general::{crear_archivo, crear_carpeta, inicializar_git, InitError};

// PHP
pub fn php(nombre: &str, git: bool) -> Result<(), InitError> {
    // carpeta principal
    crear_carpeta(nombre, "src");

    // archivos
    crear_archivo(nombre, "README.md", "hello this is my proyec");
    crear_archivo(
        &format!("{}/src", nombre),
        "main.php",
        "<?php\necho \"hola mundo\\n\";\n",
    );

    if git {
        inicializar_git(nombre)?;
        crear_archivo(nombre, ".gitignore", "");
    }

    Ok(())
}
