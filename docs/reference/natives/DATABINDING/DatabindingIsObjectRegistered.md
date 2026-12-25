---
name: DatabindingIsObjectRegistered
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingIsObjectRegistered

Checks whether the field manager knows the object. A missing object returns false.

```lua
DatabindingIsObjectRegistered(scriptObject: int64): boolean
```

## Parameters

- `scriptObject` (int64): Managed object whose fields are bound to the interface.

## Returns

Checks whether the field manager knows the object. A missing object returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- scriptObject: managed object whose fields are bound to the interface
print(DatabindingIsObjectRegistered(scriptObject))
```
