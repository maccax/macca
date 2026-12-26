---
name: SetWorldEventRegistrationMode
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetWorldEventRegistrationMode

Sets the registration mode of a world event instance.

```lua
SetWorldEventRegistrationMode(recordId: uint32, mode: integer): void
```

## Parameters

- `recordId` (uint32): Valid world event instance ID.
- `mode` (integer): Processing mode, exact meaning not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetWorldEventRegistrationMode(0, 0)
```
