---
name: RemovePedFromMount
kind: native
category: PED
status: stable
confidence: strong
---

# RemovePedFromMount

Requests removal of a ped from its mount.

```lua
RemovePedFromMount(ped: Ped, mountOptionA: boolean = false, mountOptionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `mountOptionA` (boolean): Additional mount a switch. The effect of each state is unresolved.
- `mountOptionB` (boolean): Additional mount b switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedFromMount(PlayerPedId(), true, true)
```

See also: DoesEntityExist, IsEntityAPed
