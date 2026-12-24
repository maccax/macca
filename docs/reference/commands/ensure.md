---
name: ensure
kind: command
where: server console, F8, cfg
permission: command.ensure
---

# ensure

Starts a resource, or restarts it if it is already running. In a .cfg file, a [category] starts every resource in that folder, in name order; typed in a console, the command takes one resource at a time.

```text
ensure <resource | [category]>
```

## Example

```text
ensure macca-admin-menu
```
