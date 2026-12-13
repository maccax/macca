---
name: TaskJump2
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskJump2

Assigns an alternative jump task with a target.

```lua
TaskJump2(ped: Ped, jumpDataA: bytes[16], targetEntity: Entity): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `jumpDataA` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.
- `targetEntity` (Entity): Entity used as the target or reference for the action.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.

## Example

```lua
-- TaskJump2 requires a verified, initialised record.
```
