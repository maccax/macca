---
name: entityRemoved
kind: event
side: server
cancellable: no
---

# entityRemoved

An entity created by a script, of a player or of the server, is gone for everyone: deleted, or left with no one to simulate it.

```lua
AddEventHandler('entityRemoved', function(entity) end)
```

## Arguments

- `entity` (Entity)

## Example

```lua
local cages = {}
AddEventHandler('entityRemoved', function(entity) cages[entity] = nil end)
```

## Notes

The entity no longer exists: only its number is left.
