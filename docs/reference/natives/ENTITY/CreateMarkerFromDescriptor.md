---
name: CreateMarkerFromDescriptor
kind: native
category: ENTITY
status: stable
confidence: strong
---

# CreateMarkerFromDescriptor

Creates a marker from a recognized managed descriptor and returns its ID. A null reference returns zero.

```lua
CreateMarkerFromDescriptor(markerSource: int64): integer
```

## Parameters

- `markerSource` (int64): Direct reference to a recognized managed descriptor including its options.

## Returns

The marker ID for the recognized descriptor, or 0 for a null reference.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateMarkerFromDescriptor(0))
```
