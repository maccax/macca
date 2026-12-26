---
name: TaskConfront
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskConfront

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a confrontation using a prepared task descriptor.

```lua
TaskConfront(ped: Ped, confrontData: record reference): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `confrontData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. No Lua binding for this reference layout. A prepared descriptor selects the confrontation. Acceptance can be checked separately from the actor's later behaviour.

## Example

```lua
-- TaskConfront requires a typed binding for reference arguments.
```
