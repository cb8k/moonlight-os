#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${MOONLIGHT_WIFI_CONFIG:-}" || ! -r "${MOONLIGHT_WIFI_CONFIG}" ]]; then
    printf 'MOONLIGHT_WIFI_CONFIG must point to a readable private Wi-Fi config file.\n' >&2
    exit 2
fi

if [[ -z "${MOONLIGHT_SLEEP_BMP:-}" || ! -r "${MOONLIGHT_SLEEP_BMP}" ]]; then
    printf 'MOONLIGHT_SLEEP_BMP must point to a readable native sleep-image BMP.\n' >&2
    exit 2
fi

workspace_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
toolchains_dir="$workspace_dir/../../.toolchains"
idf_path="${IDF_PATH:-$HOME/esp/esp-idf-v5.5.3}"

if [[ ! -f "$idf_path/export.sh" ]]; then
    printf 'ESP-IDF export.sh not found: %s\n' "$idf_path/export.sh" >&2
    exit 2
fi

source "$idf_path/export.sh" >/dev/null

export RUSTUP_HOME="${RUSTUP_HOME:-$toolchains_dir/rustup}"
export CARGO_HOME="${CARGO_HOME:-$toolchains_dir/cargo}"
export PATH="$CARGO_HOME/bin:$toolchains_dir/ninja-install/bin:$PATH"
export CARGO_TARGET_XTENSA_ESP32S3_ESPIDF_LINKER="$CARGO_HOME/bin/ldproxy"

if [[ -f "$toolchains_dir/esp-export.sh" ]]; then
    source "$toolchains_dir/esp-export.sh"
fi

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$workspace_dir/../../build/rustmix-idf553-ninja-target}"
export CARGO_WORKSPACE_DIR="$workspace_dir"
mkdir -p "$CARGO_TARGET_DIR"

generated_defaults="$CARGO_TARGET_DIR/moonlight-partitions.defaults"
printf 'CONFIG_PARTITION_TABLE_CUSTOM=y\nCONFIG_PARTITION_TABLE_CUSTOM_FILENAME="%s/partitions.csv"\n' \
    "$workspace_dir" > "$generated_defaults"
export ESP_IDF_SDKCONFIG_DEFAULTS="$workspace_dir/sdkconfig.defaults;$generated_defaults"

cd "$workspace_dir"
exec "$CARGO_HOME/bin/cargo" +esp -Z build-std=std,panic_abort build --release --locked \
    --target xtensa-esp32s3-espidf "$@"
