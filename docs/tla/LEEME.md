# Los modelos

Lo que más duele en un culto depende del orden en que pasan las cosas: un clic mientras la lista se corre, el celular que llega tarde, la X mientras se guarda. Las pruebas miran algunos órdenes. Estos modelos, en [TLA+](https://lamport.azurewebsites.net/tla/tla.html), miran todos los que entran en sus límites.

| Modelo | Qué promete |
|---|---|
| `Pantalla` | Nada llega al proyector sin una orden; dos clics mandan lo que eligió el primero, una vez; un Enter de más al guardar un cuadro no manda; lo corregido no vuelve viejo. |
| `Abrir` | La proyección, que se crea después del panel, termina en la pantalla que le toca y con lo que está en vivo, aunque se haya mandado algo o enchufado un cable mientras se creaba. |
| `GuardarDisco` | Un corte de luz no rompe un archivo; cerrar no pierde nada sin decirlo; un archivo trabado no frena a los demás. |
| `ArchivoDelDia` | El programa de la tarde no pisa al de la mañana, tampoco después de mirarlo, de una plantilla, de «Deshacer» o de «Rehacer». |
| `LeerYElegir` | De dos Biblias, himnarios o fondos pedidos seguidos queda el último, aunque el otro tarde más. |
| `Encontrados` | Si se toca un resultado mientras se escribe, queda listo lo que se veía en ese lugar, o nada. |
| `Musica` | El video y la música no suenan juntos; la letra sigue solo al himno que suena; al volver del negro sale la estrofa que va. |
| `Celular` | Nadie manda sin el PIN ni después de «Desconectar a todos»; lo que llega tarde no pisa al operador. |

La cabecera de cada `.tla` dice **qué no mira** y de qué archivo sale cada paso.

## Qué valen

- Un modelo es una copia a mano del código. Si el código cambia y el modelo no, deja de decir la verdad: cambialos juntos.
- Los límites son chicos: una o dos canciones, un teléfono, dos cambios, una falla del disco.
- No dicen nada de Windows, de la Mac, del cable ni de cómo se ve. Para eso están `empaque/probar-windows.ps1` y `empaque/probar-mac.sh`, que usan el programa instalado.

## Las fallas a propósito

Cada `_mal_` le devuelve al modelo una falla que el programa tuvo o podría tener. Tiene que caer en la propiedad que nombra su primera línea. Si no cae, esa propiedad no estaba mirando nada.

## Correrlos

Con Java y `tla2tools.jar` de la versión [1.7.4](https://github.com/tlaplus/tlaplus/releases/tag/v1.7.4):

```bash
docs/tla/probar.sh tla2tools.jar
```

GitHub los corre en cada cambio (`ci.yml`, trabajo `modelos`).
