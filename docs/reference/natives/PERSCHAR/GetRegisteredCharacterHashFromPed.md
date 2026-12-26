---
name: GetRegisteredCharacterHashFromPed
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetRegisteredCharacterHashFromPed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
