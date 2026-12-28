# Seguridad

## Versiones con soporte

Solo la última versión publicada en Releases recibe arreglos de seguridad.

## Cómo informar un problema

No abras un issue público. Usá el aviso privado de GitHub: pestaña **Security** → **Report a vulnerability**. Contá qué pasa, cómo reproducirlo y qué versión usás.

El mantenedor responde en un plazo de 14 días. Si el problema se confirma, el arreglo sale en una versión nueva y el aviso se publica después, con crédito para quien lo encontró si así lo quiere.

## Qué entra

- Que la app muestre en el proyector algo que el operador no mandó.
- Que un archivo de Biblia, de configuración o un logo puedan hacer que la app ejecute algo o escriba fuera de su carpeta.
- Que alguien en el wifi pueda ver o mandar algo sin el PIN, o que el control del celular quede encendido solo.
- El instalador, el desinstalador y las actualizaciones.

La app se conecta para consultar versiones nuevas en las Releases de este repositorio y, si el operador lo pide, para bajar una vez el reconocedor de voz. Ese paquete se usa solo si su huella SHA-256 es la que trae escrita el programa (ver «Privacidad» en el README). El control desde el celular abre un puerto en la red local solo mientras el operador lo tiene encendido ([decisión 0011](docs/adr/0011-la-red-local.md)).
