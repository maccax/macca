---
name: list_principals
kind: command
where: server console, F8
permission: command.list_principals
---

# list_principals

Lists who inherits whom, as lines of cfg; with a word, only those that contain it. 200 lines at most.

```text
list_principals [word]
```

## Example

```text
list_principals group.admin
```
