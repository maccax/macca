---
name: console_port
kind: convar
set_with: set (server only)
default: 40120
read_by: server
---

# console_port

The port of the web console, on this machine only (127.0.0.1, TCP): the page where you see your server, its resources and its console, and where you restart it. `macca-server --console` gives the link to enter it. 0 turns it off. Two servers on one machine need two ports. Read before the server starts, by the program that watches it: with --no-watchdog there is no web console.

## Values

0 to 65535

## Example

```cfg
set console_port 40120
```
