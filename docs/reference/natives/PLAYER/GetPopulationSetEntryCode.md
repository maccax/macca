---
name: GetPopulationSetEntryCode
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPopulationSetEntryCode

Returns a code for a selected population set model. The index must be below the model count.

```lua
GetPopulationSetEntryCode(populationSet: Hash, index: integer): integer
```

## Parameters

- `populationSet` (Hash): Population set key.
- `index` (integer): Zero-based model index.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPopulationSetEntryCode(populationSet, 0))
```
