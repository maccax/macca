---
name: IsPedDeadOrDying
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedDeadOrDying

Checks death or the dying state. A ped that does not exist counts as dead.

```lua
IsPedDeadOrDying(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is dead, dying or no longer resolves to a ped.

## Notes

Client only. This version reads the ped alone. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedDeadOrDying(PlayerPedId()))
```

See also: WasPedKnockedOut, IsPedFatallyInjured
