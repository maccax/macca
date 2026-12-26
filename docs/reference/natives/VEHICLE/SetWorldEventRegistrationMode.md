---
name: SetWorldEventRegistrationMode
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetWorldEventRegistrationMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: valid world event instance ID
-- mode: processing mode, exact meaning unconfirmed
SetWorldEventRegistrationMode(recordId, mode)
```
