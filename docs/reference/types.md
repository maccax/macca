# Types

A game native runs in a client script. Its signature gives the arguments in call order. A default written as `enabled: boolean = true` applies when the argument is missing or `nil`. To keep an earlier default while setting a later argument, pass `nil` in that position. Hidden arguments are supplied automatically and consume no Lua argument. An omitted scalar without a declared default is encoded as zero. A function can still require a valid entity, camera or other value to do anything meaningful.

| Signature type | What Lua passes and receives | Lua example |
| --- | --- | --- |
| `Entity`, `Ped`, `Vehicle`, `Group`, `Perschar` | An opaque integer returned for that reference. The same reference gives the same number, and a null reference gives 0. A made-up number can raise an error. A previously returned handle can refer to an entity that has since disappeared. A group or persistent-character record has its own role. | `local ped = PlayerPedId(); local valid = ped ~= 0 and DoesEntityExist(ped)` |
| `vector3` | Pass a constructed vector or three consecutive numbers in x, y, z order. The game receives three single-precision components. A result is one vector with .x, .y and .z. An ordinary Lua table of coordinates is rejected. In the three-number form each missing or nil component becomes zero. | `local p = GetEntityCoords(PlayerPedId()); print(p.x, p.y, p.z)` |
| `number` | A finite number within the range of a 32-bit float, rounded to single precision. The result is a Lua number. Units belong to the function. | `local speed = GetEntitySpeed(PlayerPedId()) -- m/s` |
| `integer` | A signed 32-bit integer, -2147483648 to 2147483647. Integral numbers are accepted. Wider integer inputs are narrowed to 32 bits. A signed result can be negative. Camera handles, for example, use this representation. | `local hour = GetClockHours()` |
| `uint32` | An integer with 32 unsigned bits. The accepted integer input is reduced to its low 32 bits. The result is in 0...4294967295. | `local seconds = GetUnixTimeSeconds()` |
| `boolean` | Pass true or false. Integral numbers also work, with zero false and any other integer true. The result is a Lua boolean. | `local dark = IsScreenFadedOut()` |
| `Hash` | Pass a name string to compute its 32-bit JOAAT hash or pass the numeric hash directly. Names ignore ASCII letter case and treat backslashes as slashes. A result is a signed 32-bit integer. A string containing hexadecimal digits is hashed as text. | `local law = GetHashKey("law")` |
| `int64` | Pass an integral number. The result is read as a signed 64-bit integer. In Luau, numbers use double precision. Keep numeric identifiers within the exact integer range when constructing them yourself (up to 2^53 - 1 in magnitude). A task identifier and an entity handle have different uses. | `local modelId = GetEntityModel(PlayerPedId())` |
| `string` | Pass a Lua string. A zero byte terminates the text for the game. A text result is a Lua string, or nil if the game supplies no readable text. | `local text = "hello"` |
| `bytes[N]` | Pass a binary Lua string of at most N bytes. A shorter string is padded on the right with zeros. Longer strings raise an error. N is a positive multiple of eight. The required contents depend on the function. This type occurs only in arguments. | `local eightBytes = string.char(1, 0, 0, 0, 0, 0, 0, 0)` |
| `void` | The function returns zero Lua values. | `SetEntityHeading(PlayerPedId(), 0.0)` |

`Hash` identifies a model, item or other named value according to the parameter. Call a native by its name.
Entries marked `experimental` may not be callable yet.
