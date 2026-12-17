---
name: stop
kind: command
where: server console, F8, cfg
permission: command.stop
---

# stop

Stops a resource and the resources that depend on it. In a .cfg file, it removes the resource from those started above.

```text
stop <resource>
```

## Example

```text
stop macca-admin-menu
```
