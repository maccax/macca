---
name: population_mode
kind: convar
set_with: setr (also sent to every player)
default: shared
read_by: server, player
---

# population_mode

Who runs the population: shared (the default), one provider per area (the server accepts the population only from it, the others hide theirs and show its copies); local, each player their own, not shared.

## Values

shared or local

## Example

```cfg
setr population_mode shared
```
