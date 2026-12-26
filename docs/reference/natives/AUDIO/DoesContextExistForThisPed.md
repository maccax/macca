---
name: DoesContextExistForThisPed
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# DoesContextExistForThisPed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a ped has the requested speech context. Returns false if the voice component is missing.

```lua
DoesContextExistForThisPed(ped: Ped, speechHash: Hash, option: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped whose voice is checked.
- `speechHash` (Hash): Speech context hash.
- `option` (boolean): Lookup option observed as false, exact effect unknown.

## Returns

Checks whether a ped has the requested speech context. Returns false if the voice component is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- speechHash: speech context hash
print(DoesContextExistForThisPed(PlayerPedId(), speechHash, true))
```
