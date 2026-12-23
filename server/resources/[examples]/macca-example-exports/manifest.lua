name 'macca-example-exports'
author 'Macca'
version '1.0.0'
description 'Example: calling the exports of another resource (macca-example-counter)'

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}
