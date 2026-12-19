---
name: FakeSetPedLocoInjured
kind: native
category: PED
status: stable
confidence: verified
---

# FakeSetPedLocoInjured

Applies an injured locomotion override.

```lua
FakeSetPedLocoInjured(ped: Ped, enabled: boolean = true, intensity: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include true.
- `intensity` (number): Strength of the effect. Observed values include 1, 0.8, 0.4.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
FakeSetPedLocoInjured(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
