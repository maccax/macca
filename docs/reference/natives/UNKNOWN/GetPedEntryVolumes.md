---
name: GetPedEntryVolumes
kind: native
category: UNKNOWN
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, output = GetPedEntryVolumes()
print(result, output)
```
