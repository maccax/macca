---
name: GetPedEntryVolumes
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetPedEntryVolumes

Fills a managed collection of volume identifiers to check and returns the count, up to 256.

```lua
GetPedEntryVolumes(): (uint32, int64)
```

## Returns

- `result` (uint32): Fills a managed collection of volume identifiers to check and returns the count, up to 256.
- `output` (int64): Destination for the managed collection.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedEntryVolumes())
```
