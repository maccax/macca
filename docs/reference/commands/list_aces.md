---
name: list_aces
kind: command
where: server console, F8
permission: command.list_aces
---

# list_aces

Lists the rights given and refused, as lines of cfg; with a word, only those that contain it. 200 lines at most.

```text
list_aces [word]
```

## Example

```text
list_aces group.admin
```
