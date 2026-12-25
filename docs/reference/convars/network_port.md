---
name: network_port
kind: convar
set_with: set (server only)
default: 30121
read_by: server
---

# network_port

The port of the server, to open in UDP and in TCP: the game goes over UDP (QUIC); over TCP, on the same number, players download the files of the server before they enter, and the public endpoints answer. Players do not have to type 30121; any other port goes after the address (`example.com:31143`).

## Values

1 to 65535

## Example

```cfg
set network_port 30121
```
