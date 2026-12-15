# Moonlight OS — ESP32-S3 전자잉크 오픈소스 펌웨어

[![CI](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md)

**Moonlight OS는 Waveshare ESP32-S3-ePaper-3.97용 오픈소스 전자잉크 펌웨어**입니다. Rust로 작성됐고, 중국어 UI, SD 카드 전자책 리더, 슬립 배경화면 관리, 날씨 페이지, 텍스트 채팅 페이지, 음성 어시스턴트 진입점을 갖추고 있습니다. 현재 버전은 interaction-polish-v2, 최신 릴리스는 [v0.1.0](https://github.com/kinggoer2088/moonlight-os/releases/tag/v0.1.0)입니다.

ESP32-S3 전자잉크 보드를 데모만 돌아가는 맨보드가 아니라 조용한 중국어 리더 겸 데스크 정보 화면으로 쓰고 싶다면 이 펌웨어가 그 용도입니다. 클론해서 호스트 단위 테스트 378개로 코드를 검증한 뒤, 빌드해서 기기에 올리면 됩니다.

## 기능

- **중국어 UI 리더**: SD 카드의 책을 읽고, 글자 크기 3단계(중 / 대 / 특대), 800×480 흑백 패널에 맞춘 조판
- **슬립 배경화면**: SD 카드와 휴대폰에서 배경화면 관리, 이미지가 없으면 내장 빈 이미지로 대체
- **날씨·텍스트 채팅 페이지**: 데스크 정보를 한 화면에서 확인
- **음성 어시스턴트 진입점**: XiaoZhi 보드 적응 진행 중
- **완전 오픈소스**: 폰트 비트맵 자산 포함, 클론 즉시 테스트 가능, CI 상시 검증

## 하드웨어

| 항목 | 사양 |
|---|---|
| 보드 | Waveshare ESP32-S3-ePaper-3.97 |
| MCU | ESP32-S3 |
| 디스플레이 | 3.97인치 전자잉크, 800×480, 1-bpp 흑백 |
| 저장장치 | SD 카드(책과 슬립 이미지) |

## 빠른 시작

### 먼저 테스트(하드웨어 불필요)

```bash
git clone https://github.com/kinggoer2088/moonlight-os.git
cd moonlight-os/firmware
bash ./scripts/test-host.sh
```

stable Rust에서 호스트 단위 테스트 378개를 실행합니다. CI와 같은 명령입니다.

### 펌웨어 빌드

Espressif Rust 툴체인(`rust-toolchain.toml`의 `esp` 채널, 타깃 `xtensa-esp32s3-espidf`)과 ESP-IDF 5.5.3이 필요합니다:

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

빌드 스크립트는 개인 정보가 저장소에 들어가지 않도록, 저장소 밖에 둔 두 가지 비공개 입력을 환경 변수로 받습니다: `MOONLIGHT_WIFI_CONFIG`(Wi-Fi 설정)과 `MOONLIGHT_SLEEP_BMP`(800×480 1-bpp 슬립 이미지). 슬립 이미지가 없으면 빈 이미지가 자동으로 포함되어 빌드가 그대로 성공합니다. SD 카드 예제는 `firmware/examples/sd-card/`에 있습니다.

## 프로젝트 구조

- `firmware/` — Rust 펌웨어 소스. [aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave)(MIT) 기반에 중국어 UI, 음성 진입점, 네트워크 설정 등을 추가
- `firmware/examples/sd-card/` — SD 카드 예제 설정과 슬립 이미지
- `firmware/docs/licenses/` — 폰트 라이선스(Inter / Atkinson Hyperlegible / Literata / Noto Sans SC 비트맵, SIL OFL 1.1)
- `docs/` — 프로젝트 상태 문서

## 누구에게 맞나

- Waveshare ESP32-S3-ePaper-3.97로 중국어 전자잉크 리더를 만들고 싶은 개발자
- ESP32-S3 + Rust + ESP-IDF 임베디드 개발을 공부하는 엔지니어(완성된 프로젝트, 폰트 생성 파이프라인, CI 호스트 테스트 참고 가능)
- 날씨·배경화면·채팅을 띄우는 저전력 데스크 화면이 필요한 사람

일반적인 ESP32 데모와 달리 Moonlight OS는 실기기에서 매일 쓰는 완성 펌웨어입니다. 리더 조판, 폰트 자산 파이프라인, 슬립 이미지 시스템, 단위 테스트 378개를 갖추고 있습니다.

## 자주 묻는 질문 FAQ

**어떤 하드웨어를 지원하나요?**
Waveshare ESP32-S3-ePaper-3.97(ESP32-S3 + 3.97인치 800×480 전자잉크) 전용으로 개발·테스트됐습니다. 다른 보드는 핀과 디스플레이 드라이버 이식이 필요합니다.

**무료 오픈소스인가요?**
네. 코드는 MIT 라이선스, 폰트 자산은 SIL OFL 1.1 등 오픈 라이선스입니다. 출처 표기만 하면 상업적 사용과 파생 개발도 가능합니다.

**빌드와 플래싱은 어떻게 하나요?**
먼저 `bash ./scripts/test-host.sh`로 호스트 테스트를 통과시키세요. 펌웨어 빌드에는 Espressif Rust 툴체인(esp 채널)과 ESP-IDF 5.5.3이 필요하고, `firmware/scripts/build-moonlight-m0.sh`를 실행합니다. 자세한 내용은 위 빠른 시작을 참고하세요.

**클라우드 서비스가 필요한가요?**
읽기와 배경화면 같은 핵심 기능은 완전히 오프라인으로 동작하고, 책과 이미지는 로컬 SD 카드에 있습니다. 날씨·채팅·음성 기능만 네트워크가 필요하며, Wi-Fi 설정은 빌드 시 환경 변수로 주입되고 커밋되지 않습니다.

**UI 언어는 무엇인가요?**
중국어입니다(Noto Sans SC 비트맵 폰트 내장). 문서는 간체 중국어, 번체 중국어, 영어, 일본어, 한국어, 스페인어, 프랑스어 7개 언어로 제공됩니다.

## 기여

이슈와 PR을 환영합니다. [CONTRIBUTING.md](CONTRIBUTING.md)를 참고하세요. `good first issue` 라벨부터 시작하면 좋습니다.

## 라이선스

MIT(폰트 자산은 SIL OFL 1.1 등, `firmware/docs/licenses/` 참고).
