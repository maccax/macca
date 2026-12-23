---
name: exec
kind: command
where: server console, F8, cfg
permission: command.exec
---

# exec

Reads a configuration file, inside the server folder. In a cfg, its lines count as if they were written there. In the server console, the file is read again while the server runs: its permissions replace the ones it gave before, so a line you removed is taken back; its settings are set; its resources start if they are not running yet, and nothing restarts. A setting read only at startup, such as network_port, waits for the next start. secrets.cfg is never read this way.

```text
exec <file.cfg>
```

## Example

```text
exec permissions.cfg
```
