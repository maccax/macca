---
name: GetRegisteredCharacterHashFromPed
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetRegisteredCharacterHashFromPed

Gets the registered character key for this ped. Returns zero if no record matches.

```lua
GetRegisteredCharacterHashFromPed(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

Gets the registered character key for this ped. Returns zero if no record matches.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetRegisteredCharacterHashFromPed(PlayerPedId()))
```
