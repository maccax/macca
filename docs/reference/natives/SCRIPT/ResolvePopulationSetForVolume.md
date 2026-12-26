---
name: ResolvePopulationSetForVolume
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ResolvePopulationSetForVolume

Resolves a population set key for a volume or keeps the input key if no mapping is found.

```lua
ResolvePopulationSetForVolume(volumeId: uint32, setHash: Hash): Hash
```

## Parameters

- `volumeId` (uint32): Identifier of an existing volume.
- `setHash` (Hash): Original population set hash.

## Returns

The volume's population set key, or the input key if no mapping exists.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ResolvePopulationSetForVolume(0, setHash))
```
