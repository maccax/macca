---
name: network_bindAddress
kind: convar
set_with: set (server only)
default: 127.0.0.1
read_by: server
---

# network_bindAddress

The address the server listens on. 127.0.0.1: this PC only. 0.0.0.0: open to other PCs (with an inbound firewall rule for the server and, behind a router, a port forward). The voice machine (macca-server --voice) reads its own in voice.cfg, and without it listens on every address of the machine.

## Values

an IP address

## Example

```cfg
set network_bindAddress 127.0.0.1
```
