---
name: RequestEventGroupBatch
kind: native
category: CAM
status: experimental
confidence: strong
---

# RequestEventGroupBatch

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a list of event groups with a duration and returns a request identifier.

```lua
RequestEventGroupBatch(descriptor: bytes[16], firstOption: boolean, secondOption: boolean, duration: integer): uint32
```

## Parameters

- `descriptor` (bytes[16]): Managed list of group keys.
- `firstOption` (boolean): Also register the groups.
- `secondOption` (boolean): Select an alternate processing key.
- `duration` (integer): Requested duration, 7500 observed, unit not confirmed yet.

## Returns

Submits a list of event groups with a duration and returns a request identifier.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- descriptor: managed list of group keys
-- duration: requested duration, 7500 observed, unit unconfirmed
print(RequestEventGroupBatch(descriptor, true, true, duration))
```
