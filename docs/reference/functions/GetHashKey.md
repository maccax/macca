---
name: GetHashKey
kind: function
category: MISC
status: stable
confidence: verified
---

# GetHashKey

Computes the case-insensitive 32-bit JOAAT of a name or converts an integer to its signed low 32 bits.

```lua
GetHashKey(name: string | integer): integer
```

## Parameters

- `name` (string | integer): Name to hash or integer hash to normalize.

## Returns

Signed 32-bit hash. Unsupported input returns 0.

## Notes

Client and server. Hash strings as names. For a numeric hash, pass a number.

## Example

```lua
print(GetHashKey("law"))
```

See also: joaat, GetModelCatalog
