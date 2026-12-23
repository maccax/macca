---
name: add_principal
kind: command
where: server console, F8, cfg
permission: command.add_principal
---

# add_principal

Makes a principal inherit another one. A player is player.<number> and identifier.<identifier>; builtin.everyone is everyone.

```text
add_principal <child> <parent>
```

## Example

```text
add_principal identifier.ip:127.0.0.1 group.admin
```
