# Diseño: organizar frameworks como subcomandos de lenguajes

## Intención

Agrupar los generadores de InitRu según el lenguaje al que pertenecen para que el primer nivel de la CLI muestre lenguajes y el segundo nivel sus frameworks. Esto hace más clara la relación entre `React` y JavaScript, y entre `Django` y Python.

## Enfoques considerados

- **Mantener los generadores base bajo el lenguaje y anidar los frameworks — elegido:** `initRu python <nombre>` y `initRu python django <nombre>`; `initRu javascript <nombre>` y `initRu javascript react <nombre>`. Conserva el uso directo de generadores base y elimina frameworks del nivel raíz.
- **Hacer que todas las plantillas sean subcomandos:** por ejemplo, `initRu python base <nombre>` además de `initRu python django <nombre>`. Es uniforme, pero agrega un nivel innecesario para los generadores base.

## Diseño y alcance

Los comandos raíz serán solo los lenguajes que ya soporta InitRu. Los scaffolds básicos actuales conservarán su sintaxis bajo el lenguaje; Django será subcomando de Python y React será subcomando de JavaScript. Los comandos raíz `django`/`dj` y `react`/`rt` dejarán de estar disponibles.

Se mantendrá Clap y el despacho hacia los generadores existentes. `src/cli/commands.rs` seguirá definiendo los comandos raíz y se añadirá `src/cli/frameworks.rs` para las definiciones de subcomandos de frameworks. Se actualizarán las pruebas de CLI y la documentación inglesa y española para reflejar la nueva sintaxis. No se modificarán los generadores ni sus resultados.
