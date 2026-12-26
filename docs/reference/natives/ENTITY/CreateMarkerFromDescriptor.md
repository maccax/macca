---
name: CreateMarkerFromDescriptor
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# CreateMarkerFromDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a marker from a recognized managed descriptor and returns its ID. A null reference returns zero.

```lua
CreateMarkerFromDescriptor(markerSource: int64): integer
```

## Parameters

- `markerSource` (int64): Direct reference to a recognized managed descriptor including its options.

## Returns

Creates a marker from a recognized managed descriptor and returns its ID. A null reference returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CreateMarkerFromDescriptor(markerSource)
```
