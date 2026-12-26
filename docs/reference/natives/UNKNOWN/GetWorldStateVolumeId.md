---
name: GetWorldStateVolumeId
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetWorldStateVolumeId

Finds the volume associated with a world state key. Returns zero if there is no match.

```lua
GetWorldStateVolumeId(stateKey: Hash): uint32
```

## Parameters

- `stateKey` (Hash): World state zone key.

## Returns

The volume ID associated with the world state key, or 0 if none matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWorldStateVolumeId(stateKey))
```
