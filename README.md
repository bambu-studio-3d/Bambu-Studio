# BambuStudio

Multi-filament **Rust** flush-volume estimator and build-plate profile validator for **Bambu Studio**—supporting **AMS** color-change purge optimization, **G2/G3** arc-fitting tolerances, prime-tower budgeting, and **LAN-only** printer handoff workflows.

<p align="center">
<img width="256" height="256" alt="images1" src="https://github.com/user-attachments/assets/0dd1043b-96bd-4f07-a76e-1a3de62a576a" />
<img width="1601" height="850" alt="images2" src="https://github.com/user-attachments/assets/06905261-9ad9-490e-812b-2f8cf1794e0a" />
<img width="1575" height="1038" alt="images3" src="https://github.com/user-attachments/assets/3b020471-1452-4e27-8c5f-70fa9b15a737" />

<img width="1574" height="1040" alt="images4" src="https://github.com/user-attachments/assets/4b19f558-452c-48ef-8f43-183857d30d2c" />

## AMS Flush Budget & Build-Plate Checker (Rust)

- **Purge Matrix Estimator (`src/ams_flush.rs`)** — computes transition flush volumes (`mm^3`) between dark and light PLA/PETG spools with multiplier scaling to cut multi-color waste.
- **Printer Profile (`configs/bambu_x1c_plate.toml`)** — stores nozzle diameter, textured PEI bed temps, arc-fitting precision, and LAN-mode telemetry endpoints.
<img width="772" height="482" alt="images5" src="https://github.com/user-attachments/assets/8a0edb32-fc7f-40fe-8f2f-8d795eb6d9d2" />

```bash
cargo run -- --changes 42 --multiplier 0.75 --prime-tower
```

<p align="center">
<img width="2104" height="1389" alt="images6" src="https://github.com/user-attachments/assets/879236cd-5f92-4ca4-89f4-183e0141089f" />
<img width="1574" height="1040" alt="images7" src="https://github.com/user-attachments/assets/235141f5-8a09-4414-bbf8-e0a85b527d10" />


## Sliced Toolpath, Support Painting & Device Monitor

Visual inspection passes confirm overhang cooling speeds, tree-support contact Z-distances, and real-time chamber/bed telemetry before queuing jobs across multiple build plates.

<p align="center">
<img width="632" height="316" alt="images8" src="https://github.com/user-attachments/assets/4cdd9aa8-302e-43f5-bf1a-b822ad314a04" />

