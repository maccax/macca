---
name: DatabindingIsFieldRegistered
kind: native
category: DATABINDING
status: experimental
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

Checks whether a field code is registered. Returns false if the manager is absent.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- fieldCode: field code registered with the interface
print(DatabindingIsFieldRegistered(fieldCode))
```
