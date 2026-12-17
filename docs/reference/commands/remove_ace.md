---
name: remove_ace
kind: command
where: server console, cfg
permission: command.remove_ace
---

# remove_ace

Removes a line added by add_ace.

```text
remove_ace <principal> <object> allow|deny
```

## Example

```text
remove_ace group.admin command allow
```
