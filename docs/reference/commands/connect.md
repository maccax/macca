---
name: connect
kind: command
where: launcher F8
permission: none
---

# connect

Joins a server from the launcher's F8 console: an address and its key, a `macca://` link, or `localhost` (the Macca server running on this PC; `localhost:<port>` for another one). Without the key, the launcher takes the one it already knows: your favorites and recents, the directory, or a server on this PC.

```text
connect <address> [key]
```

## Example

```text
connect localhost
```
