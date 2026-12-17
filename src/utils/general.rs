//! Utilidades generales para crear proyectos: manejo del sistema de archivos,
//! ejecución de comandos externos y normalización de nombres.

use std::fmt;
use std::fs;
use std::io;
use std::process::{Command, ExitStatus};

/// Errores que pueden producir las utilidades de inicialización de proyectos.
#[derive(Debug)]
pub enum InitError {
    /// Los datos de entrada no son válidos; el mensaje describe el problema.
    Validation(String),
    /// El proceso externo no se pudo iniciar.
    CommandSpawn {
        /// Programa que se intentó ejecutar.
        program: String,
        /// Argumentos con los que se intentó ejecutar.
        args: Vec<String>,
        /// Error del sistema que impidió iniciar el proceso.
        source: io::Error,
    },
    /// El proceso externo se inició pero terminó con un código de salida
    /// distinto de cero.
    CommandFailed {
        /// Programa que se ejecutó.
        program: String,
        /// Argumentos con los que se ejecutó.
        args: Vec<String>,
        /// Estado de salida del proceso.
        status: ExitStatus,
    },
}

impl fmt::Display for InitError {
    /// Escribe el mensaje de error, incluyendo el programa y sus argumentos
    /// cuando el fallo proviene de un comando externo.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validation(message) => write!(f, "{message}"),
            Self::CommandSpawn {
                program,
                args,
                source,
            } => {
                write!(f, "No se pudo iniciar el comando {program}")?;
                for arg in args {
                    write!(f, " {arg:?}")?;
                }
                write!(f, ": {source}")
            }
            Self::CommandFailed {
                program,
                args,
                status,
            } => {
                write!(f, "El comando {program}")?;
                for arg in args {
                    write!(f, " {arg:?}")?;
                }
                if let Some(code) = status.code() {
                    write!(f, " terminó con código {code}.")
                } else {
                    write!(f, " terminó sin un código de salida.")
                }
            }
        }
    }
}

impl std::error::Error for InitError {
    /// Devuelve el error del sistema que impidió iniciar el proceso, si lo hay.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CommandSpawn { source, .. } => Some(source),
            Self::Validation(_) | Self::CommandFailed { .. } => None,
        }
    }
}

/// Crea la carpeta `nombre` dentro de `ruta`, incluyendo los directorios
/// intermedios que falten.
///
/// # Panics
///
/// Entra en pánico si el sistema no puede crear la carpeta, por ejemplo por
/// falta de permisos o porque ya existe un archivo con ese nombre.
pub fn crear_carpeta(ruta: &str, nombre: &str) {
    let path = format!("{}/{}", ruta, nombre);
    fs::create_dir_all(&path).expect("No se pudo crear la carpeta");
}

/// Crea (o sobrescribe) el archivo `nombre` dentro de `ruta` con `contenido`.
///
/// No crea `ruta`: debe existir antes de llamar a esta función.
///
/// # Panics
///
/// Entra en pánico si no se puede escribir el archivo, por ejemplo porque
/// `ruta` no existe o no hay permisos.
pub fn crear_archivo(ruta: &str, nombre: &str, contenido: &str) {
    let path = format!("{}/{}", ruta, nombre);
    fs::write(&path, contenido).expect("No se pudo crear el archivo");
}

/// Ejecuta `comando` con `args` y espera a que termine.
///
/// Si se indica `directorio`, el comando se ejecuta con ese directorio como
/// directorio de trabajo; si es `None`, hereda el del proceso actual. La
/// salida del comando se envía directamente a la salida estándar y a la
/// salida de errores del proceso.
///
/// # Errors
///
/// Devuelve [`InitError::CommandSpawn`] si el proceso no se puede iniciar
/// (por ejemplo, porque el programa no existe) y
/// [`InitError::CommandFailed`] si se inicia pero termina con un código de
/// salida distinto de cero.
pub fn ejecutar_comando(
    comando: &str,
    args: &[&str],
    directorio: Option<&str>,
) -> Result<(), InitError> {
    // Se convierten a `String` para poder incluirlos en `InitError` si falla.
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    let mut cmd = Command::new(comando);
    if let Some(dir) = directorio {
        cmd.current_dir(dir);
    }
    let status = cmd
        .args(&args)
        .status()
        .map_err(|source| InitError::CommandSpawn {
            program: comando.to_string(),
            args: args.clone(),
            source,
        })?;

    if status.success() {
        Ok(())
    } else {
        Err(InitError::CommandFailed {
            program: comando.to_string(),
            args,
            status,
        })
    }
}

/// Inicializa un repositorio Git en `directorio` sin mostrar la salida de
/// Git (equivale a `git init -q`).
///
/// # Errors
///
/// Devuelve un [`InitError`] si Git no está instalado o si el comando falla,
/// por ejemplo porque `directorio` no existe.
pub fn inicializar_git(directorio: &str) -> Result<(), InitError> {
    ejecutar_comando("git", &["init", directorio, "-q"], None)
}

/// Convierte `nombre` en un nombre de paquete válido para npm.
///
/// npm exige nombres en minúsculas y sin caracteres especiales. La
/// conversión:
///
/// 1. pasa todo el texto a minúsculas;
/// 2. sustituye por `-` cada carácter que no sea alfanumérico ASCII, `-` o
///    `_`; por tanto, los acentos y símbolos también se sustituyen;
/// 3. recorta los `-`, `_` y `.` de los extremos;
/// 4. devuelve `"app"` si el resultado queda vacío.
///
/// Por ejemplo, `"Mi Proyecto!"` se convierte en `"mi-proyecto"`.
pub fn nombre_paquete(nombre: &str) -> String {
    let paquete: String = nombre
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    // Sin separadores sobrantes al principio ni al final.
    let paquete = paquete.trim_matches(|c| c == '-' || c == '_' || c == '.');

    if paquete.is_empty() {
        "app".to_string()
    } else {
        paquete.to_string()
    }
}
