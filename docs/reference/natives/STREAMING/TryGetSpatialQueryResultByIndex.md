---
name: TryGetSpatialQueryResultByIndex
kind: native
category: STREAMING
status: stable
confidence: strong
---

# TryGetSpatialQueryResultByIndex

Copies a spatial result with position, heading in degrees and attributes. Clears the whole output first.

```lua
TryGetSpatialQueryResultByIndex(queryId: integer, index: integer): (boolean, bytes[64])
```

## Parameters

- `queryId` (integer): ID of a completed query.
- `index` (integer): Zero-based index below the result count.

## Returns

- `result` (boolean): What it says is not confirmed yet: true, most likely, when there is a result at this index.
- `result` (bytes[64]): 64-byte output buffer aligned to 16 bytes.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, data = TryGetSpatialQueryResultByIndex(queryId, 0)
print(found, data)
```
