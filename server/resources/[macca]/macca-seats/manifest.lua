name 'macca-seats'
author 'Macca'
version '1.0.0'
description "Changes seat in a vehicle with the number keys: 1 the wheel, 2 the seat next to it, 3 and up the back seats"

shared_scripts {
    'bootstrap/sh_main.lua',
    'locales/*.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
