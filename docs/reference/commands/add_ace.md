---
name: add_ace
kind: command
where: server console, F8, cfg
permission: command.add_ace
---

# add_ace

Gives (allow) or refuses (deny) an object to a principal. An object inherits from its parent (command.restart from command), a refusal wins over everything.

```text
add_ace <principal> <object> allow|deny
```

## Example

```text
add_ace group.admin command allow
```
