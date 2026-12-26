---
name: network_loadingSeconds
kind: convar
set_with: set (server only)
default: 1800
read_by: server
---

# network_loadingSeconds

How long a game that was let in may stay silent before its slot is given back: it has not finished loading, and it takes no file. Taking files starts the count again. The player reads why. 0: a game that never finishes loading keeps its slot as long as it stays connected.

## Values

seconds, from 60 to 86400; 0 to never send them away

## Example

```cfg
set network_loadingSeconds 1800
```
