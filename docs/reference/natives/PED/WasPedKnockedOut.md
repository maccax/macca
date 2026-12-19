---
name: WasPedKnockedOut
kind: native
category: PED
status: stable
confidence: strong
---

# WasPedKnockedOut

Checks whether the ped was knocked unconscious.

```lua
WasPedKnockedOut(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped was knocked unconscious, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(WasPedKnockedOut(PlayerPedId()))
```

See also: IsPedDeadOrDying, IsPedFatallyInjured
