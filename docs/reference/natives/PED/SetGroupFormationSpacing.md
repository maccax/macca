---
name: SetGroupFormationSpacing
kind: native
category: PED
status: stable
confidence: strong
---

# SetGroupFormationSpacing

Sets three spacing parameters for the group formation.

```lua
SetGroupFormationSpacing(group: Entity, spacingA: number, spacingB: number, spacingC: number): void
```

## Parameters

- `group` (Entity): Handle of the group whose formation should change.
- `spacingA` (number): Additional spacing a parameter. Its interpretation and accepted range are not confirmed yet.
- `spacingB` (number): Additional spacing b parameter. Its interpretation and accepted range are not confirmed yet.
- `spacingC` (number): Additional spacing c parameter. Its interpretation and accepted range are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGroupFormationSpacing(PlayerPedId(), 1.0, 1.0, 1.0)
```
