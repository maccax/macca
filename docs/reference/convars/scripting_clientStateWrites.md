---
name: scripting_clientStateWrites
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# scripting_clientStateWrites

Clients may write their own state and the state of the entities they simulate for everyone (state:set with true). 0: only server scripts write states.

## Values

0 or 1

## Example

```cfg
set scripting_clientStateWrites 1
```
