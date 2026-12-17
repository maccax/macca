---
name: exec
kind: command
where: cfg
permission: none
---

# exec

Reads another configuration file, inside the server folder. secrets.cfg is never read this way.

```text
exec <file.cfg>
```

## Example

```text
exec config_sv.cfg
```
