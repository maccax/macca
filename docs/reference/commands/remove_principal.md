---
name: remove_principal
kind: command
where: server console, F8, cfg
permission: command.remove_principal
---

# remove_principal

Removes a line added by add_principal.

```text
remove_principal <child> <parent>
```

## Example

```text
remove_principal identifier.ip:127.0.0.1 group.admin
```
