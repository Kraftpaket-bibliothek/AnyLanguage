### 1. Device 1: Smart Spectacles (Thin-Client Sensor & Ear-Output Node)

The spectacles contain zero heavy ML compute. Their sole job is to capture **60 GHz subvocal radar frames** and **beamformed brow-mic audio**, stream both to the lapel hub, and play back **translated audio** through open-ear temple-tip transducers.

#### Complete Hardware List (Spectacles)

| Subsystem | Part / Component | Specific Part Number / Form Factor | Qty | Purpose & Placement |
| --- | --- | --- | --- | --- |
| **Subvocal Radar** | 60 GHz FMCW Radar MMIC | **Infineon BGT60TR13C** (6.5 × 5.0 × 0.85 mm AiP) | 1 | Mounted on the inner right nasal bridge/lower rim, angled 25° inward/downward toward cheek & jawline. |
| **Radar Clock** | 80 MHz Reference Crystal | Kyocera CX2016DB (2.0 × 1.6 mm SMD) | 1 | Required external reference oscillator for the BGT60TR13C RF-PLL. |
| **Main MCU & Radio** | Dual-Core BLE Audio SoC | **Nordic nRF5340-QKAA** (aQFN-94, 7 × 7 mm) | 1 | Right temple PCB; reads SPI radar FIFO, runs 2-mic beamforming, manages LC3 LE Audio + BLE data link. |
| **Brow Microphones** | Digital PDM MEMS Mics | **Knowles SPH0641LU4H-1** (3.5 × 2.65 × 0.98 mm) | 2 | Embedded along top brow bar (45 mm spacing) for forward endfire beamforming & chest-nulling. |
| **Temple Speakers** | Micro Open-Ear Drivers | **USound Ganymede MEMS** or **Knowles RAB-32257** (11 × 15 mm) | 2 | Integrated into left and right ear-hook temple tips, angled toward ear canal. |
| **Audio Amplifier** | Ultra-Low-Power Stereo Amp | **TI TAS2563** or **MAX98357A** (WLP package) | 2 | Drives the left and right temple speakers via I2S from the nRF5340. |
| **Power Management** | Wearable PMIC + Charger | **Nordic nPM1300** (QFN-32) | 1 | Provides regulated 1.8 V (radar/IO) and 3.0 V rails, fuel gauge, and USB-C/pogo charging. |
| **Battery** | Curved/Slim Temple LiPo | **180 mAh 3.85V High-Density LiPo** (5 × 8 × 38 mm) | 1 | Housed inside the left temple arm to balance the right-temple PCB weight. |
| **Frame & Radome** | Nylon PA12 / TR-90 Chassis | Custom 3D-printed SLS Nylon (1.2 mm wall over radar) | 1 | PA12 nylon has a low dielectric constant ($\varepsilon_r \approx 2.8$), acting as a transparent radome for 60 GHz waves. |

#### Technical Specifications (Spectacles)

* **Total Target Weight:** 38–42 g (distributed 50/50 between left battery temple and right compute/radar temple).
* **Radar Parameters:** 58.0–63.5 GHz FMCW sweep (5.5 GHz bandwidth → ~2.7 cm range resolution; micro-Doppler phase sensitivity < 0.05 mm for tongue/cheek motion), 1 TX / 3 RX antennas, 12-bit ADC at 2 MSps, 100 Hz frame rate, ~65 mW duty-cycled power.
* **Audio Capture:** 16 kHz / 16-bit dual-mic PDM input, cardioid forward beamformer with >12 dB attenuation at -90° (chest direction).
* **Wireless Link to Lapel Hub:** **Bluetooth 5.3 LE Audio (CIS)** carrying bidirectional LC3 audio (32 kbps uplink mic + 32 kbps downlink temple audio) + **BLE 2M PHY L2CAP channel** (~320 kbps continuous throughput) for compressed range-Doppler radar frames.
* **Power & Runtime:** ~145 mW average active draw → **~4.5 hours** continuous operation on 180 mAh cell.

---

### 2. Device 2: Lapel Compute Hub (Single Entry/Exit Sound Gateway)

Worn on the upper chest/collar or carried in hand (when you need to converse)  via a rear neodymium magnetic backplate, this unit houses the NPU compute module, battery, outward loudspeaker, and tactile controls.

#### Complete Hardware List (Lapel Compute Hub)

| Subsystem | Part / Component | Specific Part Number / Form Factor | Qty | Purpose & Placement |
| --- | --- | --- | --- | --- |
| **Compute SoM** | Edge AI System-on-Module | **Qualcomm QCS6490 SoM** (e.g., Thundercomm TurboX C6490) or **Radxa CM5 (RK3588S)** | 1 | Runs Radar-Conformer, Distil-Whisper ASR, MarianMT (`EN↔DE`), Piper TTS, and WebRTC AEC3. |
| **Memory & Storage** | On-Module LPDDR5 + UFS | **8 GB LPDDR5 + 64 GB UFS 3.1** (integrated on SoM) | 1 | Holds all 4 quantized INT8 neural models resident in RAM simultaneously. |
| **Wireless Co-Processor** | Dedicated LE Audio Radio | **Nordic nRF5340** (connected via UART/SPI to SoM) | 1 | Handles deterministic isochronous BLE Audio (CIS) + radar packet framing without Linux kernel jitter. |
| **Outward Speaker** | High-Excursion Micro-Driver | **Peerless by Tymphany PMT-28N25AL01** (28 mm) + passive radiator | 1 | Front-firing acoustic chamber; delivers clear ~82 dB SPL speech at 0.5 m in noisy environments. |
| **Speaker Amplifier** | Smart Class-D Mono Amp | **TI TAS2563** (with IV-sense speaker protection) | 1 | Maximizes loudness from a 28 mm driver without excursion distortion; provides clean digital reference for AEC3. |
| **UI & Controls** | Tactile Controls & Feedback | Capacitive touch pad + physical slide mute switch + **DRV2605L** LRA haptic + RGB LED | 1 | Push-to-talk / lock toggle for silent speech; haptic confirmation of translation state. |
| **Power & Charging** | Multi-Cell/High-Current PMIC | **TI BQ25895** (USB-C fast charge) + **TPS65987D** + 3.3V/1.8V/0.9V bucks | 1 | Supports 10W USB-C charging and peak 5W NPU bursts. |
| **Battery** | High-Discharge LiPo Pack | **1,600 mAh 3.85V LiPo** (38 × 42 × 7.5 mm, 6.16 Wh) | 1 | Positioned behind an insulating air gap against the rear magnetic plate. |
| **Enclosure & Thermal** | CNC Anodized Aluminum | 6061-T6 Aluminum front/side bezel (52 × 52 × 16 mm) + polycarbonate rear clip | 1 | Front/side aluminum chassis acts as a passive heatsink radiating heat away from the user's chest. |

#### Technical Specifications (Lapel Compute Hub)

* **Dimensions & Weight:** 52 × 52 × 16 mm; ~58 g (supported comfortably by a dual-magnet N52 neodymium backing plate through shirt fabric).
* **AI Compute:** 6 to 12 TOPS INT8 NPU (Hexagon DSP on QCS6490 or 3-core NPU on RK3588S) running Linux (Yocto / Debian ARM64) with ONNX Runtime / QNN execution provider.
* **Acoustic Output:** 100 Hz – 16 kHz frequency response, 82 dB SPL @ 0.5 m, <1.5% THD, sealed 3.2 cc acoustic back-volume.
* **Thermal Envelope:** 2.1 W average active conversational power (duty-cycled via VAD & radar motion detector); max skin-side rear temperature < 37.5 °C.
* **Battery Life:** **~2.8 hours** continuous active translation; **14 hours** standby.

---

### 3. Physical & Circuit Architecture

#### A. Spectacles Internal Layout & PCB Partitioning

To prevent the glasses from slipping forward on the nose, weight must be strictly balanced along the temple arms rather than concentrated at the front frame:

```
   [Left Temple Arm]                 [Front Frame / Rim]                 [Right Temple Arm]
┌─────────────────────┐        ┌─────────────────────────────┐        ┌─────────────────────┐
│ 180 mAh LiPo Cell   │        │  Mic L               Mic R  │        │ nRF5340 + Antenna   │
│                     │  4-pin │ (Brow Array - 45mm spacing) │  8-pin │ nPM1300 PMIC        │
│ Temple Speaker L    ├──FPC───┤                             ├──FPC───┤ TAS2563 Audio Amp   │
│ (Open-Ear Tip)      │ (Hinge)│      [BGT60TR13C Radar]     │ (Hinge)│ Temple Speaker R    │
└─────────────────────┘        │   (Inner Right Nose Bridge) │        └─────────────────────┘
                               └─────────────────────────────┘

```

* **Hinge Routing:** Flexible Printed Circuits (FPCs) with polyimide stiffeners pass through the temple hinges:
* **Left Hinge FPC (4 conductors):** `VBAT`, `GND`, `SPK_L+`, `SPK_L-`.
* **Right Hinge FPC (8 conductors):** `1.8V`, `GND`, `SPI_CLK`, `SPI_MOSI`, `SPI_MISO`, `SPI_CS/IRQ`, `PDM_CLK`, `PDM_DATA`.


* **Radar Placement Geometry:** The `BGT60TR13C` sits inside a dedicated cavity at the lower-inner right rim (adjacent to the nose pad), tilted **25° inward and 20° downward** so its $\pm 45^\circ$ main beam illuminates the right cheek, corner of the mouth, upper/lower lips, and submental (under-chin) tongue muscles without hitting the nose bridge.

#### B. Lapel Hub Internal Stack-Up & Acoustic Isolation

Inside the 16 mm thickness of the lapel hub, components are stacked in three thermally and acoustically isolated layers:

```
  FRONT (Outward Facing)
  ├── [CNC Aluminum Bezel + Speaker Grille]
  ├── Layer 1 (6.5 mm): 28mm Speaker Driver (sealed 3.2cc acoustic chamber) + RGB LED + Touch Pad
  ├── Layer 2 (4.5 mm): Main Carrier PCB (QCS6490/RK3588S SoM, nRF5340, TAS2563, PMIC) + Thermal Pad to Bezel
  ├── Layer 3 (5.0 mm): 1.5mm Aerogel/Air Thermal Barrier + 1,600 mAh LiPo Battery
  └── [Polycarbonate Rear Housing + Dual N52 Magnetic Shirt Clasp]
  BACK (Chest Facing)

```

* **Thermal Path:** Heat from the SoM is conducted forward through a 1.5 mm silicone thermal pad directly into the CNC aluminum front bezel (convecting into ambient air), while the air gap and polycarbonate rear shell insulate the user's chest.
* **Acoustic Gateway Routing:**
1. **Outbound Path (You $\rightarrow$ Listener):** Spectacles `BGT60TR13C` $\rightarrow$ SPI $\rightarrow$ `nRF5340` (FFT + Range-Doppler compression) $\rightarrow$ BLE L2CAP $\rightarrow$ Hub `nRF5340` $\rightarrow$ UART/SPI $\rightarrow$ `SoM NPU` (Radar-Conformer $\rightarrow$ MarianMT $\rightarrow$ Piper TTS) $\rightarrow$ I2S $\rightarrow$ `TAS2563` $\rightarrow$ **28 mm Hub Speaker**.
2. **Inbound Path (Listener $\rightarrow$ You):** Spectacles `Dual PDM Mics` $\rightarrow$ `nRF5340` (Beamformer + LC3 Encode) $\rightarrow$ BLE CIS $\rightarrow$ Hub `nRF5340` $\rightarrow$ `SoM` (**WebRTC AEC3** subtracts outbound TTS reference $\rightarrow$ Distil-Whisper ASR $\rightarrow$ MarianMT $\rightarrow$ Piper TTS) $\rightarrow$ Hub `nRF5340` (LC3 Encode) $\rightarrow$ BLE CIS $\rightarrow$ Spectacles `nRF5340` $\rightarrow$ I2S $\rightarrow$ **Temple Speakers**.

**List of topics for which Research papers are needed**
1. Battery management in IoT devices.
2. Communication protocol for two devices without wires.
3. Caching algorithms.
4. Inter-Process Communication in IoT devices.
5. Race Condition prevention in IoT devices.
