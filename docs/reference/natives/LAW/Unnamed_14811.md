---
name: Unnamed_14811
kind: native
category: LAW
status: experimental
confidence: guess
---

# Unnamed_14811

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks a ped component against a structured report. The result combines a record lookup with a separate condition.

```lua
Unnamed_14811(ped: Ped, report: input pointer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `report` (input pointer): Caller-owned input storage in position 2. What exactly it is for is not known yet. The observed memory access extends at least 159 bytes from the base.

## Returns

Boolean. Checks a ped component against a structured report.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14811` is a placeholder. An idea? Open an issue.
