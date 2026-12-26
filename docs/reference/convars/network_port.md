---
name: network_port
kind: convar
set_with: set (server only)
default: 30121
read_by: server
---

# network_port

The port of the server, to open in UDP: the game goes through it, and so do the files players download before they enter. In TCP, on the same number, the public endpoints answer, and a file host takes the files of the server. Players do not have to type 30121; any other port goes after the address (`example.com:31143`).

## Values

1 to 65535

## Example

```cfg
set network_port 30121
```
