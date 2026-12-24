# Changan X5 Plus — official compatibility assessment

Updated: 2026-12-24

## Decision

Do not bundle Changan Connect X / SDA vehicle SDK into PHOENIX CAR AI yet. Public Changan material confirms that a developer platform and SDK/API catalogue exist, but the public material reviewed does not establish that the X5 Plus head unit is an eligible target for that platform or that its vehicle-service APIs are exposed to third-party apps on this model.

This is a compatibility gate, not a rejection of the platform. Adding undocumented SDK artifacts or guessing vehicle interfaces would risk an incompatible build and could interfere with factory functions.

## What Changan officially documents

The official Changan X5 Plus model page lists:
- 10.25-inch or 12.3-inch center touchscreen depending on trim.
- Factory phone connectivity; selected higher trims list Huawei HiCar and ICCOA Carlink.
- Selected trims list navigation, intelligent cockpit interaction, voice wake-free features, and OTA.
- The published specification does not identify the head-unit Android API level, CPU/SoC, ABI, third-party APK installation policy, or a public X5 Plus vehicle-control SDK.

Official model page: https://www.changan.com.cn/m_car/x5-plus

Changan's Connect X developer portal describes a vehicle ecosystem with SDK development kits, API library, developer tools, and scene/device integrations. The public overview describes the platform at ecosystem level; it does not explicitly list X5 Plus as a supported vehicle in the reviewed public material.

Official developer portal:
- https://open.sda.changan.com.cn/
- https://open.sda.changan.com.cn/docCenter?documentNodeId=1930458723576033282&marketCode=documentCenter

## Compatibility distinction

| Integration route | Public evidence for X5 Plus | PHOENIX decision |
|---|---|---|
| Direct Android APK on factory head unit | Not confirmed by official X5 Plus specifications | Do not assume installability |
| Changan Connect X / SDA SDK | SDK/API portal exists; X5 Plus eligibility not confirmed | Do not add SDK until Changan confirms model + head-unit software eligibility and grants the matching package |
| Huawei HiCar / ICCOA Carlink projection | Listed on selected trims in official model specifications | Potential supported display/audio route; requires exact trim, regional version, and projection compatibility validation |
| Android Automotive OS app | No official evidence that this X5 Plus head unit runs AAOS | Do not target AAOS as if confirmed |
| Vehicle controls (windows, HVAC, doors, roof) | No public authorized X5 Plus third-party API confirmed | Keep disabled; do not use CAN, reverse engineering, or undocumented broadcasts |

Android Auto and Android Automotive OS are different deployment models. Android Automotive is the in-vehicle OS; Android Auto projects a phone experience to a compatible head unit. Neither can be inferred solely from the presence of a touchscreen or phone-mirroring feature.

Reference: https://developers.google.com/cars

## Package strategy

1. Keep PHOENIX's Android shell independent of proprietary Changan APIs.
2. Build the first deployable package as a normal Android application only after the actual head-unit install policy and Android profile are verified.
3. If the car only supports HiCar/Carlink projection, create a phone-side companion/projection integration only against the relevant public developer programme and its accepted app categories; do not pretend this installs a native app on the car.
4. Add Connect X SDK only after the official portal account exposes the actual SDK download, supported vehicle list, API documentation, licence, and sample project for X5 Plus.
5. Keep all native speech assets ABI-specific and preserve the hard 1 GiB ceiling including expanded APK, model/runtime assets, and the 128 MiB reserve.
6. Keep vehicle control proposals disabled until Changan provides documented, authorized APIs and the implementation passes safety review.

## Exact evidence needed to unlock native integration

- X5 Plus model year / generation and trim.
- Market/region and infotainment software version/build.
- Android version/API level, supported ABI, SoC, and RAM from the head-unit read-only device profile.
- Written Changan confirmation that this exact head unit accepts third-party APKs or is enrolled in Connect X.
- If Connect X applies: the exact SDK package, supported vehicle list, API docs, terms/licence, and official sample app.
- If using projection: exact HiCar/Carlink generation and the applicable official developer requirements.

## Current conclusion

The safest confirmed route is to preserve factory software and validate the model's listed phone-projection capability. Direct native installation and Connect X vehicle APIs remain unverified for X5 Plus. No proprietary package has been added because no compatible, licensed X5 Plus SDK package has yet been obtained.
