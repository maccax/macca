---
name: warn
kind: command
where: server console, F8
permission: command.warn
---

# warn

Warns a player. Macca carries it to their game, where a resource of your server shows it: it listens to the client event `playerWarned`, and calls ConfirmWarning once the player has read it, like the `macca-example-notices` resource. The console says when they read it, or that nothing shows it. Their history keeps it. A resource that has its own `warn` command keeps it.

```text
warn <player number> <reason>
```

## Example

```text
warn 3 No vehicle in the green zone
```
