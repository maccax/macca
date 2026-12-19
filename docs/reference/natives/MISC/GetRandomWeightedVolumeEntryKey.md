---
name: GetRandomWeightedVolumeEntryKey
kind: native
category: MISC
status: stable
confidence: strong
---

# GetRandomWeightedVolumeEntryKey

Picks a nonzero key using the weights of volume entries. Returns zero if no key is selected.

```lua
GetRandomWeightedVolumeEntryKey(volumeId: integer): uint32
```

## Parameters

- `volumeId` (integer): Volume containing weighted entries.

## Returns

Unsigned 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRandomWeightedVolumeEntryKey(0))
```
