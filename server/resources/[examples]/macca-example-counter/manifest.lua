name 'macca-example-counter'
author 'Macca'
version '1.0.0'
description 'Example: a resource that offers exports (a counter shared between resources)'

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
