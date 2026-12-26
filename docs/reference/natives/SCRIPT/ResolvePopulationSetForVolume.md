---
name: ResolvePopulationSetForVolume
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ResolvePopulationSetForVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resolves a population set key for a volume or keeps the input key if no mapping is found.

```lua
ResolvePopulationSetForVolume(volumeId: uint32, setHash: Hash): Hash
```

## Parameters

- `volumeId` (uint32): Identifier of an existing volume.
- `setHash` (Hash): Original population set hash.

## Returns

Resolves a population set key for a volume or keeps the input key if no mapping is found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- setHash: original population set hash
print(ResolvePopulationSetForVolume(volumeId, setHash))
```
