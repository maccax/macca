---
name: Sqlite.execute
kind: function
category: DATA
status: stable
confidence: verified
---

# Sqlite.execute

Writes in the SQLite file of your resource, data/sqlite/<resource>.db: nothing to install, and no other resource reads it.

```lua
Sqlite.execute(sql: string, values: table?): (integer, integer?)
```

## Parameters

- `sql` (string): One query, with a '?' for each value. Never join a value into the text: that is how a player rewrites your query.
- `values` (table?): One value per '?', in order: texts, numbers, booleans. An empty one is written Sqlite.null: a nil is refused, so that a forgotten variable never becomes an empty value in silence.

## Returns

The number of rows found and written, even when their value was already the same; then the number given to the added row.

## Notes

Server only, in a thread or an event handler: the script waits, the server does not. An error of the database is an error of your script: pcall catches it. The file is made at the first call. Whole numbers over 2^53 come as text; a BOOLEAN column gives true or false; dates come as text. While your resource stops, it returns nil at once and the write is still done, before anything the restarted resource asks.

## Example

```lua
-- one more car for the player number 12
CreateThread(function()
    local changed, id = Sqlite.execute('INSERT INTO cars (owner, model) VALUES (?, ?)', { 12, 'akane' })
    print('car number', id)
end)
```

See also: Sqlite.query, Sqlite.transaction
