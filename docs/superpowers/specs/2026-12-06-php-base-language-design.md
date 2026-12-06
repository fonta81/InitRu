# Diseño: agregar PHP como lenguaje base

## Intención

Agregar PHP a InitRu como lenguaje de primer nivel, con un scaffold base equivalente al de los demás lenguajes (`bash`, `rust`, `c`, etc.). El objetivo es que `InitRu php <nombre>` genere un proyecto PHP mínimo listo para editar, sin dependencias externas ni frameworks.

## Objetivos

- Exponer `InitRu php <nombre>` con el alias `ph`.
- Generar `src/main.php` con un "hola mundo" ejecutable.
- Generar `README.md`, consistente con los demás generadores base.
- Con `-g`, inicializar Git y crear `.gitignore`.
- Cubrir el comportamiento con pruebas de integración y documentarlo en inglés y español.

## No objetivos

- No se agrega Laravel, Symfony ni ningún framework como subcomando.
- No se usa Composer ni `composer.json`.
- No se ejecuta `php` ni ningún comando externo durante la generación.
- No se adopta una estructura web (`public/index.php`).

## Anti-objetivos

- Requerir PHP instalado para poder generar el proyecto.
- Romper la convención `src/main.<ext>` que usan los demás generadores base.
- Cambiar el comportamiento de los lenguajes existentes.

## Restricciones

- Rust 2024 y Clap 4 derive, como el resto del proyecto.
- Usar los helpers existentes de `src/utils/general.rs` (`crear_carpeta`, `crear_archivo`, `inicializar_git`).
- Mantener el estilo actual de generadores (un archivo por lenguaje en `src/make/`).
- Los tests de integración usan el patrón Unix con stubs de comandos ya presente.

## Enfoques considerados

- **Scaffold base con `src/main.php` — elegido:** replica la estructura de `bash`/`rust`/`c`, no exige toolchain y mantiene el cambio pequeño.
- **Estructura web con `public/index.php`:** más idiomática para aplicaciones web, pero rompe la convención `src/main.<ext>` y no aporta nada sin servidor ni framework.
- **PHP con framework (Laravel/Symfony):** útil para proyectos reales de PHP, pero el usuario pidió solo el lenguaje base; además exige Composer y agranda mucho el alcance.

## Diseño y alcance

- `src/make/php.rs`: `pub fn php(nombre: &str, git: bool) -> Result<(), InitError>`.
  - Crea `src/`.
  - Crea `src/main.php` con `<?php` seguido de `echo "hola mundo\n";`.
  - Crea `README.md` con el mismo texto placeholder que los demás generadores base.
  - Si `git` es verdadero, llama a `inicializar_git(nombre)?` y crea `.gitignore` vacío.
- `src/make/mod.rs`: declara `mod php;` y reexporta `php`.
- `src/cli/commands.rs`: variante `Php { name: String }` con `visible_alias = "ph"`.
- `src/cli/run.rs`: brazo que despacha a `make::php(&name, cli.git)`.
- `tests/php.rs`: pruebas de integración con stubs de `git`.
  - Genera el proyecto y verifica `src/main.php`, `README.md` y el contenido.
  - Verifica que `.gitignore` solo exista con `-g`.
  - Verifica que `--help` liste `php` y `ph`.
- `tests/cli.rs`: agrega `php` y `ph` a la lista de comandos esperados.
- `README.md` y `README.es.md`: sección de características, tabla de comandos, alias y ejemplos.

## Decisiones dejadas al constructor

- Redacción exacta de la sección de PHP en ambos README.
- Contenido exacto del mensaje de "hola mundo" (se mantiene la convención existente de `hola mundo`).
- Si el `.gitignore` vacío se crea igual que en `bash` o se omite; se prefiere crearlo para mantener simetría con `-g`.
