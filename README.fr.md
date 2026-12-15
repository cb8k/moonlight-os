# Moonlight OS — Firmware open source pour e-paper ESP32-S3

[![CI](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md)

**Moonlight OS est un firmware open source pour la Waveshare ESP32-S3-ePaper-3.97**, écrit en Rust, avec une interface en chinois, un lecteur de livres électroniques sur carte SD, la gestion des fonds d'écran de veille, une page météo, une page de discussion texte et une entrée d'assistant vocal. Version actuelle : interaction-polish-v2 ; dernière version publiée : [v0.1.0](https://github.com/kinggoer2088/moonlight-os/releases/tag/v0.1.0).

Si vous avez une carte e-paper ESP32-S3 et que vous voulez une liseuse chinoise silencieuse doublée d'un écran d'informations de bureau plutôt qu'une simple carte de démonstration, c'est le firmware conçu pour cela : clonez-le, lancez les 378 tests unitaires hôte pour vérifier le code, puis compilez-le et flashez-le sur votre appareil.

## Fonctionnalités

- **Lecteur à interface chinoise** : livres depuis la carte SD, trois tailles de police (moyenne / grande / très grande), composition optimisée pour le panneau monochrome 800×480
- **Fond d'écran de veille** : gestion des images de veille sur la SD et depuis le téléphone ; une image blanche intégrée prend le relais si aucune n'est fournie
- **Pages météo et discussion texte** : les informations du bureau sur un seul écran
- **Entrée d'assistant vocal** : adaptation à la carte XiaoZhi en cours
- **Open source complet** : polices bitmap incluses, prêt à cloner et tester, vérifié par la CI

## Matériel

| Élément | Spécification |
|---|---|
| Carte | Waveshare ESP32-S3-ePaper-3.97 |
| MCU | ESP32-S3 |
| Écran | E-paper 3,97", 800×480, 1 bpp monochrome |
| Stockage | Carte SD (livres et images de veille) |

## Démarrage rapide

### D'abord les tests (sans matériel)

```bash
git clone https://github.com/kinggoer2088/moonlight-os.git
cd moonlight-os/firmware
bash ./scripts/test-host.sh
```

378 tests unitaires hôte avec Rust stable — la même commande que la CI.

### Compiler le firmware

Nécessite la chaîne d'outils Rust d'Espressif (`rust-toolchain.toml` épingle le canal `esp`, cible `xtensa-esp32s3-espidf`) et ESP-IDF 5.5.3 :

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

Le script de compilation reçoit deux entrées privées conservées hors du dépôt et passées par variables d'environnement, afin que les données personnelles n'entrent jamais dans git : `MOONLIGHT_WIFI_CONFIG` (configuration Wi-Fi) et `MOONLIGHT_SLEEP_BMP` (image de veille 800×480 1 bpp). Sans image de veille, une image blanche est intégrée automatiquement et la compilation réussit quand même. Les exemples de carte SD se trouvent dans `firmware/examples/sd-card/`.

## Structure du projet

- `firmware/` — code source du firmware en Rust, basé sur [aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave) (MIT) avec des modifications locales : interface chinoise, entrée vocale, configuration réseau
- `firmware/examples/sd-card/` — exemple de configuration SD et image de veille
- `firmware/docs/licenses/` — licences des polices (bitmaps Inter / Atkinson Hyperlegible / Literata / Noto Sans SC, SIL OFL 1.1)
- `docs/` — documents d'état du projet

## Pour qui ?

- Les développeurs possédant une Waveshare ESP32-S3-ePaper-3.97 qui veulent une liseuse e-paper en chinois
- Les ingénieurs qui étudient le développement embarqué ESP32-S3 + Rust + ESP-IDF : un projet complet avec pipeline de polices et tests CI hôte à étudier
- Toute personne construisant un écran de bureau basse consommation pour la météo, le fond d'écran et la discussion

Contrairement aux projets de démonstration ESP32 génériques, Moonlight OS est un firmware complet utilisé au quotidien sur du vrai matériel : composition du lecteur, pipeline de polices, système d'images de veille et 378 tests unitaires.

## Questions fréquentes

**Quel matériel Moonlight OS prend-il en charge ?**
Il est développé et testé uniquement pour la Waveshare ESP32-S3-ePaper-3.97 (ESP32-S3 + e-paper 3,97" 800×480). Les autres cartes nécessitent d'adapter les broches et le pilote d'écran.

**Est-ce gratuit et open source ?**
Oui. Le code est sous licence MIT ; les polices utilisent des licences ouvertes comme SIL OFL 1.1. L'usage commercial et les dérivés sont autorisés avec attribution.

**Comment compiler et flasher ?**
Lancez d'abord `bash ./scripts/test-host.sh`. La compilation du firmware nécessite la chaîne Rust d'Espressif (canal esp) plus ESP-IDF 5.5.3, puis `firmware/scripts/build-moonlight-m0.sh`. Voir le démarrage rapide ci-dessus.

**Faut-il un service cloud ?**
Les fonctions principales — lecture et fond d'écran — marchent entièrement hors ligne ; livres et images vivent sur la carte SD locale. Seules la météo, la discussion et la voix ont besoin du réseau, et la configuration Wi-Fi est injectée à la compilation par variable d'environnement, jamais commitée.

**Quelle est la langue de l'interface ?**
Le chinois, avec les polices bitmap Noto Sans SC. La documentation existe en chinois simplifié, chinois traditionnel, anglais, japonais, coréen, espagnol et français.

## Contribuer

Les issues et PR sont les bienvenus — voir [CONTRIBUTING.md](CONTRIBUTING.md). Commencez par le label `good first issue`.

## Licence

MIT (polices sous SIL OFL 1.1 et similaires ; voir `firmware/docs/licenses/`).
