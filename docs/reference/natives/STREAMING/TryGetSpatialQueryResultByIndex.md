---
name: TryGetSpatialQueryResultByIndex
kind: native
category: STREAMING
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetSpatialQueryResultByIndex(queryId, index)
```
