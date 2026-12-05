# Diseño: aplanar el despacho de comandos CLI

## Intención

Hacer más fácil seguir `src/cli/run.rs` evitando el `match` interno que actualmente resuelve los casos de Python y JavaScript.

## Enfoques considerados

- **Aplanar a un solo `match` — elegido:** expresar cada ruta como un brazo directo sobre `cli.command`. El despacho permanece centralizado y no cambia de nivel de anidación.
- **Extraer helpers por lenguaje:** acorta el bloque principal, pero traslada la misma lógica de selección a otras funciones.

## Diseño y alcance

Reescribir únicamente el despacho de `run.rs` como patrones explícitos en un solo `match`, manteniendo las rutas actuales para scaffolds base, Django y React, así como los errores para nombre ausente o combinaciones inválidas. Se conservarán el parseo, los generadores, los mensajes, el código de salida y el manejo final de `InitError`; no se cambiará el comportamiento de los otros comandos.
