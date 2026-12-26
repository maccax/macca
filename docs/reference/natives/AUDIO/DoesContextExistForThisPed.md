---
name: DoesContextExistForThisPed
kind: native
category: AUDIO
status: stable
confidence: strong
---

# DoesContextExistForThisPed

Checks whether a ped has the requested speech context. Returns false if the voice component is missing.

```lua
DoesContextExistForThisPed(ped: Ped, speechHash: Hash, option: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped whose voice is checked.
- `speechHash` (Hash): Speech context hash.
- `option` (boolean): Lookup option observed as false, exact effect unknown.

## Returns

True if the ped has the requested speech context, false without a voice component.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesContextExistForThisPed(PlayerPedId(), speechHash, true))
```
