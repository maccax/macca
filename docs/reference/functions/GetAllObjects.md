---
name: GetAllObjects
kind: function
category: ENTITY
status: stable
confidence: strong
---

# GetAllObjects

Lists the objects that the scripts of the server created (CreateObject).

```lua
GetAllObjects(): {Object}
```

## Returns

The objects of the server, as a list.

## Notes

Server only. The same as GetGamePool('CObject'). Seen in game on 22/12/2026.

## Example

```lua
for _, object in ipairs(GetAllObjects()) do
    print(object, GetEntityCoords(object))
end
```

See also: CreateObject, GetGamePool
