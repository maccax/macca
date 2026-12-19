---
name: AddFleeTargetPed
kind: native
category: TASK
status: stable
confidence: strong
---

# AddFleeTargetPed

Adds a ped to the actor's list of targets to flee.

```lua
AddFleeTargetPed(ped: Ped, targetPed: Ped, distance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `distance` (number): Distance requested by the operation, in world distance units.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddFleeTargetPed(PlayerPedId(), PlayerPedId(), 1.0)
```
