---
name: GetRegisteredCharacterHashFromPed
kind: native
category: PERSCHAR
status: stable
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

The registered character key for this ped, or 0 if no record matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRegisteredCharacterHashFromPed(PlayerPedId()))
```
