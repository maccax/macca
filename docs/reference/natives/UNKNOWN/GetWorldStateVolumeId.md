---
name: GetWorldStateVolumeId
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetWorldStateVolumeId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds the volume associated with a world state key. Returns zero if there is no match.

```lua
GetWorldStateVolumeId(stateKey: Hash): uint32
```

## Parameters

- `stateKey` (Hash): World state zone key.

## Returns

Finds the volume associated with a world state key. Returns zero if there is no match.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- stateKey: world state zone key
print(GetWorldStateVolumeId(stateKey))
```
