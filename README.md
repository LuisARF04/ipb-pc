# Tienda para PC

Versión de escritorio (Windows 10 y 11) de la app de inventario y ventas.
Usa los mismos datos que la app del móvil (`tienda-inventario`) a través de Supabase.

## Cómo se obtiene el programa

No hay que instalar nada en la computadora para compilarlo. Cada vez que se sube un cambio a
la rama `main`, GitHub Actions compila el programa en una máquina con Windows y publica el
instalador en **Releases** (`Tienda_1.0.X_x64-setup.exe`).

El programa usa WebView2, la pieza de Windows que dibuja la ventana (no necesita Chrome ni
ningún navegador). Ya viene en Windows 11 y en Windows 10 actualizado. Si una PC no la tuviera,
el instalador la descarga sola, y para eso esa vez necesita internet.

La primera vez que se abre, Windows puede mostrar "Windows protegió su PC" porque el
programa no está firmado: tocar **Más información** y luego **Ejecutar de todas formas**.

## Cómo se vincula a una tienda

1. En la app del móvil, la tienda debe tener su ID generado (Configuración, ID de la tienda).
2. En la PC se escribe ese ID. La PC muestra un código de 6 cifras.
3. En el móvil aparece la solicitud con el mismo código. Se aprueba como:
   - **Mío, acceso total**: la PC puede crear, editar y borrar productos y anular ventas.
   - **Amigo, vender y ver**: solo puede ver el inventario, vender y cobrar deudas.

Cada tienda queda separada en la misma base de datos: nadie ve una tienda si el dueño no lo aprobó.

## Estructura

```
src/index.html              toda la app (HTML, CSS y JS en un archivo)
src/vendor/                 supabase.js y la fuente Outfit (se descargan al compilar)
src-tauri/                  la parte de Windows (Tauri 2): ventana, guardar archivos
.github/workflows/build.yml compila y publica el instalador
app-icon.png                icono (se convierte a todos los tamaños al compilar)
```
