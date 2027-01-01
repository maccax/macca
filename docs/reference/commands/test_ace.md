---
name: test_ace
kind: command
where: server console, F8
permission: command.test_ace
---

# test_ace

Tells whether a player, a resource (resource.my_garage) or another principal has an object, and which lines of the list decide it.

```text
test_ace <player number|principal> <object>
```

## Example

```text
test_ace 3 command.restart
```
