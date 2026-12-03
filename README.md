# System Terminal

A desktop system monitor written in Rust. **System Terminal** shows live hardware and resource telemetry in a single window: CPU, per-core load, GPU, memory, disks, network, sensors and running processes.

Built as a course project for **System Programming** by Azer Hesenov (group 604.24E).

![System Terminal overview](docs/screenshot.png)

> <img width="1026" height="805" alt="image" src="https://github.com/user-attachments/assets/f99b35a6-d5ac-4d7d-a9ad-238c5e6ce96c" />


## Overview

System Terminal is a lightweight alternative to a task manager. The interface has a sidebar for navigation and a content area with the selected page. All data refreshes automatically every second, so you always see the current state of the machine.

### Pages

| Page | What it shows |
| --- | --- |
| **Overview** | Summary cards: CPU, GPU, RAM, storage, network, sensors and the current process |
| **CPU Cores** | Load of every CPU core |
| **GPU** | Graphics card information |
| **Memory & Disk** | RAM usage and storage capacity |
| **Network** | Interfaces, download and upload speed, total received data |
| **Sensors** | Hardware temperatures and sensors |
| **Processes** | List of running processes |

## Libraries

| Library | Purpose |
| --- | --- |
| [`iced`](https://github.com/iced-rs/iced) | Graphical user interface |
| [`sysinfo`](https://github.com/GuillaumeGomez/sysinfo) | CPU, memory, disks, network, sensors and process data |
| [`gfxinfo`](https://github.com/IsaacMarovitz/gfxinfo) | GPU information |

All dependencies and their exact versions are listed in `Cargo.toml` and `Cargo.lock`.

## Installation

### Requirements

- [Rust toolchain](https://www.rust-lang.org/tools/install) (install with `rustup`)
- Linux with a desktop environment

### Build and run

Clone the repository and go to the project folder:

```bash
git clone <https://github.com/azerrr18/rust-monitor> rust-monitor
cd rust-monitor
```





Run the application in release mode:

```bash
cargo run --release --locked --bin system-terminal
```

The `--locked` flag makes Cargo use the exact dependency versions from `Cargo.lock`. The first build takes a few minutes because all dependencies are compiled.

If your copy of the project is at `/home/azer/rust-monitor`, the commands are:

```bash
cd /home/azer/rust-monitor
cargo run --release --locked --bin system-terminal
```

## Demo
 <



https://github.com/user-attachments/assets/342af4de-19d4-461b-8749-0da183e93e98









## How it works

- The whole application has one state with a single `System` object from `sysinfo`.
- A `Page` enum describes the current page, and a `Navigate` message switches it.
- A timer subscription sends a `Tick` message every second, and `update` refreshes the data.
- Every page is a separate `view` function that only draws the data it receives.

## Author

**Azer Hesenov**
