use iced::widget::{button, column, text};
use iced::{Element, Result};
use std::thread;
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, RefreshKind, System};

#[derive(Debug, Clone, Default)]
struct Processor {
    frequency: u64,
    vendor: String,
    brand: String,
    usage: f32,
}

#[derive(Debug, Clone, Default)]
struct Ram {
    total_memory: f32,
    used_memory: f32,
    free_memory: f32,
}

#[derive(Debug, Clone, Default)]
struct DiskUsage {
    available_space: f32,
    total_space: f32,
}

#[derive(Debug, Clone, Default)]

struct Processes {
    process_id: u64,
    process_name: String,
    process_memory: f32,
}

#[derive(Debug, Clone, Default)]
struct AppState {
    processor: Processor,
    ram: Ram,
    disk: DiskUsage,
    process: Processes,
}

#[derive(Debug, Clone)]
enum Message {
    Refresh,
}

fn main() -> Result {
    iced::run(system_info, view)
}

fn system_info(state: &mut AppState, message: Message) {
    match message {
        Message::Refresh => {
            let mut sys = System::new_with_specifics(
                RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
            )
            .expect("failed to initialize system information");
            thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
            sys.refresh_cpu_all();

            let mut memory = System::new_with_specifics(
                RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
            )
            .expect("failed to initialize memory information");
            memory.refresh_memory();

            state.ram.total_memory = memory.total_memory() as f32;
            state.ram.used_memory = memory.used_memory() as f32;
            state.ram.free_memory = memory.free_memory() as f32;

            if let Ok(disks) = Disks::new_with_refreshed_list() {
                state.disk.total_space = 0.0;
                state.disk.available_space = 0.0;
                for disk in &disks {
                    state.disk.total_space += disk.total_space() as f32;
                    state.disk.available_space += disk.available_space() as f32;
                }
            }

            if let Some(cpu) = sys.cpus().first() {
                state.processor.frequency = cpu.frequency();
                state.processor.vendor = cpu.vendor_id().to_owned();
                state.processor.brand = cpu.brand().to_owned();
                state.processor.usage = cpu.usage();
            }

            if let Ok(mut my_system) = System::new_all() {
                my_system.refresh_all();

                if let Ok(pid) = sysinfo::get_current_pid() {
                    if let Some(process) = my_system.process(pid) {
                        state.process.process_name = process.name().to_string_lossy().into_owned();
                        state.process.process_id = pid.as_u32() as u64;
                        state.process.process_memory = process.memory() as f32;
                    }
                }
            }
        }
    }
}

fn view(state: &AppState) -> Element<'_, Message> {
    column![
        text("Information about the CPU").size(20),
        text(format!("CPU brand: {}", state.processor.brand)),
        text(format!("CPU vendor: {}", state.processor.vendor)),
        text(format!("CPU frequency: {} MHz", state.processor.frequency)),
        text(format!("CPU usage: {:.1}%", state.processor.usage)),
        text(format!(
            "Memory used: {} Gb",
            state.ram.used_memory / 1024.0 / 1024.0 / 1024.0
        )),
        text(format!(
            "Memory total: {} Gb",
            state.ram.total_memory / 1024.0 / 1024.0 / 1024.0
        )),
        text(format!(
            "Free Ram total: {} Gb",
            state.ram.free_memory / 1024.0 / 1024.0 / 1024.0
        )),
        text(format!(
            "Disk available: {} Gb",
            state.disk.available_space / 1024.0 / 1024.0 / 1024.0
        )),
        text(format!(
            "Disk total: {} Gb",
            state.disk.total_space / 1024.0 / 1024.0 / 1024.0
        )),
        text(format!("Process name: {}", state.process.process_name)),
        text(format!("Process Id: {}", state.process.process_id)),
        text(format!(
            "Process memory: {} Kb",
            state.process.process_memory / 1024.0
        )),
        button("Refresh").on_press(Message::Refresh),
    ]
    .into()
}
