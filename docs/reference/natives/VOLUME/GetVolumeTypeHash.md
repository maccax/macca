---
name: GetVolumeTypeHash
kind: native
category: VOLUME
status: stable
confidence: strong
---

# GetVolumeTypeHash

Returns a volume type hash based on the volume's capabilities, or zero for an unknown type.

```lua
GetVolumeTypeHash(volume: integer): Hash
```

## Parameters

- `volume` (integer): Handle of the volume whose type is requested.

## Returns

32-bit hash.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeTypeHash(0))
```
