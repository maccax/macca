---
name: Unnamed_13815
kind: native
category: PED
status: experimental
confidence: strong
---

# Unnamed_13815

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks a third character condition. Returns three if the lookup succeeds and the value meets the threshold, otherwise one. The quantity measured is unknown.

```lua
Unnamed_13815(ped: Ped, selector: integer, optionA: boolean, optionB: boolean, optionC: boolean): uint32
```

## Parameters

- `ped` (Ped): Live character reference.
- `selector` (integer): Lookup key. Zero selects the context default.
- `optionA` (boolean): First lookup option. Its effect is unknown.
- `optionB` (boolean): Second lookup option, independent of the first.
- `optionC` (boolean): Last lookup option. Its effect is unknown.

## Returns

uint32 value.

## Notes

Experimental client call. The binding supplies reserved slots automatically. The client has no matching result marker. This call discards the result.

Nobody knows its real name yet: `Unnamed_13815` is a placeholder. An idea? Open an issue.
