# AGENTS.md

## Proyecto
Servidor MCP en Rust (stdio) para configurar un servidor de Discord desde Claude Desktop.

## Estructura
- `src/domain`: modelos, `Change` y el trait `DiscordGateway`. No depende de otras capas.
- `src/application`: validación y planes (vista previa y aplicación).
- `src/infrastructure`: API REST de Discord.
- `src/server.rs`: herramientas MCP y formato de salida.
- `src/main.rs`: configuración y ensamblaje.

## Reglas de arquitectura
1. Inversión de dependencias: la lógica usa interfaces; los proveedores se cambian sin tocarla.
2. Separación de responsabilidades: datos, negocio y presentación no se mezclan.
3. Alta cohesión: cada módulo tiene un solo propósito.
4. DRY: centralizar lo repetido; tolerar duplicación menor (2-3 líneas).
5. YAGNI: abstraer solo ante un patrón evidente.

## Seguridad
- Nunca escribir `DISCORD_TOKEN` en el código, commits, logs ni chats. El repositorio es público.
- Sin borrar, expulsar ni banear, y sin otorgar Administrador, salvo que Luis lo pida.
- Todo cambio en Discord pasa por `preview_change` y la confirmación de Luis antes de `apply_change`.

## Forma de trabajo
- Cambios a archivos existentes: entregar un `.patch` (git diff).
- Al revisar código: primero listar las reglas violadas y por qué.
- Al generar código: versión modular y breve explicación de cómo se aplicó cada regla.
- Las pruebas pesadas las ejecuta Luis. No afirmar que algo funciona sin haberlo ejecutado.

## Comandos
- `cargo fmt --all`
- `cargo xtask arch-check`: dirección de dependencias entre capas
- `cargo xtask verify`: fmt, clippy, tests y arch-check
- `cargo build --release`
