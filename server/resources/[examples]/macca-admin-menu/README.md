# macca-admin-menu

The admin menu: a list driven with the keyboard (**F6**). Lua keeps the levels, the web page only shows them.

| Key | Action |
|---|---|
| arrow keys | move, change a value |
| Enter / Backspace | select / go back |
| Tab | search in the list |
| F | add to favorites |
| Esc | close |

**Right**: `command.adminmenu`, in `permissions.cfg`. The server checks it each time the menu opens and for each action.

## Add a level

In a module: `Levels.<name> = function(argument) return { title, subtitle, items } end`. An item:

| Field | Meaning |
|---|---|
| `type` | `button` (default), `checkbox`, `list`, `slider`, `separator` |
| `label`, `description`, `trailing` | its text, the detail below the list, the text on the right |
| `value`, `options`, `min`, `max`, `step` | the value of a checkbox, a list or a slider |
| `submenu` | the level it opens: `'name'` or `'name:argument'` |
| `action`, `change` | `function(value) return 'message' end` |
| `locked`, `disabled` | shown, but refused |

## Build the interface

`cd interface`, `npm install`, then `npm run build`: it writes `web/`, which is committed.
