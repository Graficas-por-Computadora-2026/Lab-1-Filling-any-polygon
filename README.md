# Lab 1: rellenado de polígonos

Implementación en Rust usando el `Framebuffer`, `Image` y líneas de Bresenham del tutorial de gráficas.

## Ejecutar

```bash
cargo run --release
```

El programa genera `out.bmp` y `out.png` en la raíz del proyecto.

## Ramas

- `Poligon-1`: polígono 1 amarillo con borde blanco.
- `Poligon-2`: polígono 2 azul con borde blanco.
- `Poligon-3`: polígono 3 rojo con borde blanco.
- `Poligon-4`: polígono 4 verde con el polígono 5 como agujero.
- `main`: integración de las ramas mediante merges.

El relleno utiliza scanlines con regla par-impar y las coordenadas dadas en la consigna.
