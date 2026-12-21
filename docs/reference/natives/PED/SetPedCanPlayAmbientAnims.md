---
name: SetPedCanPlayAmbientAnims
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCanPlayAmbientAnims

Controls whether the ped can play ambient animations.

```lua
SetPedCanPlayAmbientAnims(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: the game's idle poses show on the two main characters.

## Example

```lua
SetPedCanPlayAmbientAnims(ped, true)
SetPedCanPlayAmbientBaseAnims(ped, true)
```

See also: DoesEntityExist, IsEntityAPed
