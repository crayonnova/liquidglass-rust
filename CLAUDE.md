@AGENTS.md

## Claude-only

- Start of session: activate `caveman` and `ponytail:ponytail` skills (full).
- Delegating work to subagents: use Herdr, not the Agent tool. Run `herdr --skill` for the current CLI instructions, then split a sibling pane and `herdr agent start <name> --kind claude --pane <id>`; prompt with `herdr agent prompt <name> "..." --wait`.
- Prompt for any agent implementing a spec must tell it to load `rust-best-practices` (plus caveman + ponytail) per AGENTS.md.
