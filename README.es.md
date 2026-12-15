# Moonlight OS — Firmware de código abierto para e-paper ESP32-S3

[![CI](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md)

**Moonlight OS es firmware de código abierto para la Waveshare ESP32-S3-ePaper-3.97**, escrito en Rust, con interfaz en chino, lector de libros electrónicos desde tarjeta SD, gestión de fondos de pantalla de reposo, página del tiempo, página de chat de texto y entrada de asistente de voz. Versión actual: interaction-polish-v2; última versión publicada: [v0.1.0](https://github.com/kinggoer2088/moonlight-os/releases/tag/v0.1.0).

Si tienes una placa e-paper ESP32-S3 y quieres un lector en chino silencioso y pantalla de información de escritorio en lugar de una placa de demostración, este es el firmware pensado para eso: clónalo, ejecuta las 378 pruebas unitarias de host para verificar el código y luego compílalo y súbelo a tu dispositivo.

## Funciones

- **Lector con interfaz en chino**: libros desde la tarjeta SD, tres tamaños de fuente (mediano / grande / extragrande), composición ajustada al panel monocromo de 800×480
- **Fondo de reposo**: gestiona las imágenes de reposo en la SD y desde el móvil; si no hay imagen, se usa una en blanco integrada
- **Páginas del tiempo y chat de texto**: la información del escritorio en una pantalla
- **Entrada de asistente de voz**: adaptación a la placa XiaoZhi en curso
- **Código abierto completo**: incluye los mapas de bits de fuentes, listo para clonar y probar, verificado por CI

## Hardware

| Elemento | Especificación |
|---|---|
| Placa | Waveshare ESP32-S3-ePaper-3.97 |
| MCU | ESP32-S3 |
| Pantalla | E-paper de 3,97", 800×480, 1 bpp monocromo |
| Almacenamiento | Tarjeta SD (libros e imágenes de reposo) |

## Inicio rápido

### Primero las pruebas (sin hardware)

```bash
git clone https://github.com/kinggoer2088/moonlight-os.git
cd moonlight-os/firmware
bash ./scripts/test-host.sh
```

378 pruebas unitarias de host con Rust stable, el mismo comando que ejecuta CI.

### Compilar el firmware

Requiere la cadena de herramientas Rust de Espressif (`rust-toolchain.toml` fija el canal `esp`, objetivo `xtensa-esp32s3-espidf`) y ESP-IDF 5.5.3:

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

El script de compilación recibe dos entradas privadas que se guardan fuera del repositorio y se pasan por variables de entorno, para que los datos personales nunca entren en git: `MOONLIGHT_WIFI_CONFIG` (configuración Wi-Fi) y `MOONLIGHT_SLEEP_BMP` (imagen de reposo 800×480 de 1 bpp). Sin imagen de reposo se integra una en blanco automáticamente y la compilación funciona igual. Los ejemplos de tarjeta SD están en `firmware/examples/sd-card/`.

## Estructura del proyecto

- `firmware/` — código fuente del firmware en Rust, basado en [aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave) (MIT) con cambios locales: interfaz en chino, entrada de voz, configuración de red
- `firmware/examples/sd-card/` — configuración de ejemplo de SD e imagen de reposo
- `firmware/docs/licenses/` — licencias de fuentes (mapas de bits Inter / Atkinson Hyperlegible / Literata / Noto Sans SC, SIL OFL 1.1)
- `docs/` — documentos de estado del proyecto

## Para quién es

- Desarrolladores con una Waveshare ESP32-S3-ePaper-3.97 que quieren un lector e-paper en chino
- Ingenieros que estudian desarrollo embebido con ESP32-S3 + Rust + ESP-IDF: un proyecto completo con pipeline de fuentes y pruebas CI de host para aprender
- Cualquiera que monte una pantalla de escritorio de bajo consumo para tiempo, fondo y chat

A diferencia de los proyectos demo genéricos de ESP32, Moonlight OS es firmware completo usado a diario en hardware real: composición del lector, pipeline de fuentes, sistema de imágenes de reposo y 378 pruebas unitarias.

## Preguntas frecuentes

**¿Qué hardware admite Moonlight OS?**
Se desarrolla y prueba solo para la Waveshare ESP32-S3-ePaper-3.97 (ESP32-S3 + e-paper de 3,97" 800×480). Otras placas requieren adaptar pines y controlador de pantalla.

**¿Es gratis y de código abierto?**
Sí. El código tiene licencia MIT; las fuentes usan licencias abiertas como SIL OFL 1.1. El uso comercial y los derivados están permitidos con atribución.

**¿Cómo lo compilo y lo subo a la placa?**
Ejecuta primero `bash ./scripts/test-host.sh`. La compilación del firmware necesita la cadena Rust de Espressif (canal esp) más ESP-IDF 5.5.3, y luego `firmware/scripts/build-moonlight-m0.sh`. Consulta el inicio rápido.

**¿Necesita un servicio en la nube?**
Las funciones principales —lectura y fondo— funcionan totalmente sin conexión; los libros y las imágenes viven en la tarjeta SD local. Solo el tiempo, el chat y la voz necesitan red, y la configuración Wi-Fi se inyecta al compilar mediante variable de entorno, nunca se confirma en git.

**¿En qué idioma está la interfaz?**
En chino, con fuentes de mapa de bits Noto Sans SC. La documentación está en chino simplificado, chino tradicional, inglés, japonés, coreano, español y francés.

## Contribuir

Los issues y PR son bienvenidos: consulta [CONTRIBUTING.md](CONTRIBUTING.md). Empieza por la etiqueta `good first issue`.

## Licencia

MIT (fuentes bajo SIL OFL 1.1 y similares; ver `firmware/docs/licenses/`).
