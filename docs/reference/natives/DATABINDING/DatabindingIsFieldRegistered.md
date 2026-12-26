---
name: DatabindingIsFieldRegistered
kind: native
category: DATABINDING
status: stable
confidence: strong
---

# DatabindingIsFieldRegistered

Checks whether a field code is registered. Returns false if the manager is absent.

```lua
DatabindingIsFieldRegistered(fieldCode: uint32): boolean
```

## Parameters

- `fieldCode` (uint32): Field code registered with the interface.

## Returns

True if the field code is registered, false if the manager is absent.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingIsFieldRegistered(0))
```
