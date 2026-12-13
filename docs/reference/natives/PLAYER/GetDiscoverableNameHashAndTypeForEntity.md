---
name: GetDiscoverableNameHashAndTypeForEntity
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# GetDiscoverableNameHashAndTypeForEntity

Looks up an entity's discoverable name and writes its type to an output argument.

```lua
GetDiscoverableNameHashAndTypeForEntity(entity: Entity, nameType: out<integer>): Hash
```

## Parameters

- `entity` (Entity): World entity used as the target or attachment reference.
- `nameType` (out<integer>): Writable name category. Failure writes 4.

## Returns

Discovered name hash, or 0 on failure. The separate output receives its category.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetDiscoverableNameHashAndTypeForEntity.
```
