use gfxinfo::Gpu;
use iced::widget::{button, column, container, progress_bar, row, rule, scrollable, text, Space};
use iced::{time, Alignment, Background, Border, Color, Element, Length, Subscription, Theme};
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, Networks, ProcessesToUpdate, System};

const GB: f32 = 1024.0 * 1024.0 * 1024.0;

#[derive(Debug, Clone, Default)]
struct Processor {
    frequency: u64,
    vendor: String,
    brand: String,
    usage: f32,
}

#[derive(Debug, Clone, Default)]
struct GpuState {
    available: bool,
    vendor: String,
    model: String,
    family: String,
    load_pct: u32,
    used_vram: u64,
    total_vram: u64,
    temperature_mc: u32,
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
struct NetworkInterfaceStat {
    name: String,
    rx_bytes_per_sec: f64,
    tx_bytes_per_sec: f64,
    total_rx: u64,
    total_tx: u64,
}

#[derive(Debug, Clone, Default)]
struct NetworkState {
    download_bytes_per_sec: f64,
    upload_bytes_per_sec: f64,
    total_received: u64,
    total_transmitted: u64,
    interfaces: Vec<NetworkInterfaceStat>,
}

#[derive(Debug, Clone, Default)]
struct SensorReading {
    label: String,
    temp_c: Option<f32>,
    max_c: Option<f32>,
}

#[derive(Debug, Clone, Default)]
struct SensorsState {
    cpu_temp_c: Option<f32>,
    gpu_temp_c: Option<f32>,
    fan_rpm: Option<u32>,
    readings: Vec<SensorReading>,
}

#[derive(Debug, Clone, Default)]
struct AppState {
    processor: Processor,
    gpu: GpuState,
    ram: Ram,
    disk: DiskUsage,
    process: Processes,
    network: NetworkState,
    sensors: SensorsState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Overview,
    CpuCores,
    Gpu,
    MemoryAndDisk,
    Network,
    Sensors,
    Processes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ProcessSort {
    #[default]
    Memory,
    Cpu,
    Name,
}

#[derive(Debug, Clone)]
enum Message {
    Navigate(Page),
    SortProcesses(ProcessSort),
    Tick,
}

struct App {
    page: Page,
    process_sort: ProcessSort,
    sys: System,
    disks: Disks,
    networks: Networks,
    components: Components,
    last_network_tick: Instant,
    gpu: Option<Box<dyn Gpu>>,
    state: AppState,
}

impl Default for App {
    fn default() -> Self {
        let sys = System::new_all().expect("failed to init system");
        let disks = Disks::new_with_refreshed_list().expect("failed to init disks");
        let networks = Networks::new_with_refreshed_list().expect("failed to init networks");
        let components = Components::new_with_refreshed_list().expect("failed to init components");
        let gpu = gfxinfo::active_gpu().ok();
        let mut app = Self {
            page: Page::default(),
            process_sort: ProcessSort::default(),
            sys,
            disks,
            networks,
            components,
            last_network_tick: Instant::now(),
            gpu,
            state: AppState::default(),
        };
        app.fill_state();
        app
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("System Terminal")
        .theme(Theme::Dark)
        .window(window_settings())
        .subscription(App::subscription)
        .run()
}

fn window_settings() -> iced::window::Settings {
    let mut settings = iced::window::Settings::default();
    #[cfg(target_os = "windows")]
    {
        settings.platform_specific.drag_and_drop = false;
    }
    settings
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Navigate(page) => {
                self.page = page;
                if page == Page::Processes {
                    self.sys.refresh_processes(ProcessesToUpdate::All, true);
                }
            }
            Message::SortProcesses(sort) => self.process_sort = sort,
            Message::Tick => {
                self.sys.refresh_cpu_all();
                self.sys.refresh_memory();
                if self.page == Page::Processes {
                    self.sys.refresh_processes(ProcessesToUpdate::All, true);
                } else if let Ok(pid) = sysinfo::get_current_pid() {
                    self.sys
                        .refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                }
                self.disks.refresh(true);
                self.networks.refresh(true);
                self.components.refresh(true);
                self.fill_state();
            }
        }
    }

    fn fill_state(&mut self) {
        let s = &mut self.state;

        s.ram.total_memory = self.sys.total_memory() as f32;
        s.ram.used_memory = self.sys.used_memory() as f32;
        s.ram.free_memory = self.sys.free_memory() as f32;

        s.disk.total_space = 0.0;
        s.disk.available_space = 0.0;
        for disk in &self.disks {
            s.disk.total_space += disk.total_space() as f32;
            s.disk.available_space += disk.available_space() as f32;
        }

        s.processor.usage = sanitize_pct(self.sys.global_cpu_usage());
        if let Some(cpu) = self.sys.cpus().first() {
            s.processor.frequency = cpu.frequency();
            s.processor.vendor = cpu.vendor_id().to_owned();
            s.processor.brand = cpu.brand().to_owned();
        }

        if let Some(gpu) = &self.gpu {
            let info = gpu.info();
            s.gpu.available = true;
            s.gpu.vendor = gpu.vendor().to_owned();
            s.gpu.model = gpu.model().to_owned();
            s.gpu.family = gpu.family().to_owned();
            s.gpu.load_pct = info.load_pct().min(100);
            s.gpu.used_vram = info.used_vram();
            s.gpu.total_vram = info.total_vram();
            s.gpu.temperature_mc = info.temperature();
        } else {
            s.gpu.available = false;
        }

        if let Ok(pid) = sysinfo::get_current_pid() {
            if let Some(p) = self.sys.process(pid) {
                s.process.process_name = p.name().to_string_lossy().into_owned();
                s.process.process_id = pid.as_u32() as u64;
                s.process.process_memory = p.memory() as f32;
            }
        }

        let elapsed_secs = self.last_network_tick.elapsed().as_secs_f64().max(0.001);
        self.last_network_tick = Instant::now();

        let mut total_rx_delta: u64 = 0;
        let mut total_tx_delta: u64 = 0;
        let mut total_rx: u64 = 0;
        let mut total_tx: u64 = 0;
        let mut ifaces = Vec::new();

        for (name, data) in &self.networks {
            let rx = data.received();
            let tx = data.transmitted();
            total_rx_delta = total_rx_delta.saturating_add(rx);
            total_tx_delta = total_tx_delta.saturating_add(tx);
            total_rx = total_rx.saturating_add(data.total_received());
            total_tx = total_tx.saturating_add(data.total_transmitted());
            ifaces.push(NetworkInterfaceStat {
                name: name.to_string_lossy().into_owned(),
                rx_bytes_per_sec: rx as f64 / elapsed_secs,
                tx_bytes_per_sec: tx as f64 / elapsed_secs,
                total_rx: data.total_received(),
                total_tx: data.total_transmitted(),
            });
        }
        ifaces.sort_by(|a, b| {
            (b.rx_bytes_per_sec + b.tx_bytes_per_sec)
                .partial_cmp(&(a.rx_bytes_per_sec + a.tx_bytes_per_sec))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        s.network = NetworkState {
            download_bytes_per_sec: total_rx_delta as f64 / elapsed_secs,
            upload_bytes_per_sec: total_tx_delta as f64 / elapsed_secs,
            total_received: total_rx,
            total_transmitted: total_tx,
            interfaces: ifaces,
        };

        let mut cpu_temp_c: Option<f32> = None;
        let mut gpu_temp_c: Option<f32> = if s.gpu.available && s.gpu.temperature_mc > 0 {
            Some(s.gpu.temperature_mc as f32 / 1000.0)
        } else {
            None
        };
        let mut fan_rpm: Option<u32> = None;
        let mut readings = Vec::new();

        for component in &self.components {
            let label = component.label().to_owned();
            let lower = label.to_lowercase();
            let temp = component.temperature().filter(|t| t.is_finite());
            let max_c = component.max().filter(|t| t.is_finite());

            if cpu_temp_c.is_none()
                && (lower.contains("cpu")
                    || lower.contains("package")
                    || lower.contains("core")
                    || lower.contains("tctl")
                    || lower.contains("tdie"))
            {
                cpu_temp_c = temp;
            }
            if gpu_temp_c.is_none() && lower.contains("gpu") {
                gpu_temp_c = temp;
            }
            if fan_rpm.is_none() && lower.contains("fan") {
                if let Some(val) = temp {
                    if val >= 0.0 {
                        fan_rpm = Some(val.round() as u32);
                    }
                }
            }

            readings.push(SensorReading {
                label,
                temp_c: temp,
                max_c,
            });
        }

        if cpu_temp_c.is_none() {
            cpu_temp_c = readings.iter().find_map(|r| r.temp_c);
        }

        s.sensors = SensorsState {
            cpu_temp_c,
            gpu_temp_c,
            fan_rpm,
            readings,
        };
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn view(&self) -> Element<'_, Message> {
        let sidebar = container(
            column![
                text("System Terminal").size(18),
                text("Live Monitor")
                    .size(12)
                    .color(Color::from_rgb(0.58, 0.63, 0.70)),
                rule::horizontal(1),
                nav_button("Overview", Page::Overview, self.page),
                nav_button("CPU Cores", Page::CpuCores, self.page),
                nav_button("GPU", Page::Gpu, self.page),
                nav_button("Memory & Disk", Page::MemoryAndDisk, self.page),
                nav_button("Network", Page::Network, self.page),
                nav_button("Sensors", Page::Sensors, self.page),
                nav_button("Processes", Page::Processes, self.page),
            ]
            .spacing(8)
            .width(Length::Fill),
        )
        .width(190)
        .height(Length::Fill)
        .padding(14)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(0.10, 0.11, 0.14))),
            border: Border {
                color: Color::from_rgb(0.20, 0.22, 0.27),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });

        let content: Element<'_, Message> = match self.page {
            Page::Overview => overview_view(&self.state),
            Page::CpuCores => cpu_cores_view(&self.sys),
            Page::Gpu => gpu_view(&self.state.gpu),
            Page::MemoryAndDisk => memory_and_disk_view(&self.state, &self.disks),
            Page::Network => network_view(&self.state.network),
            Page::Sensors => sensors_view(&self.state.sensors),
            Page::Processes => processes_view(&self.sys, self.process_sort),
        };

        row![
            sidebar,
            container(
                scrollable(content)
                    .width(Length::Fill)
                    .height(Length::Fill)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
        ]
        .into()
    }
}

fn sanitize_pct(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

fn nav_button(label: &str, page: Page, active: Page) -> Element<'_, Message> {
    button(text(label))
        .width(Length::Fill)
        .style(if page == active {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::Navigate(page))
        .into()
}

fn sort_button(label: &str, sort: ProcessSort, active: ProcessSort) -> Element<'_, Message> {
    button(text(label).size(13))
        .style(if sort == active {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::SortProcesses(sort))
        .into()
}

fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .padding(16)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(0.13, 0.15, 0.19))),
            border: Border {
                color: Color::from_rgb(0.23, 0.26, 0.32),
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn card_header<'a>(title: &'a str, badge: String, accent: Color) -> Element<'a, Message> {
    row![
        text(title).size(16),
        Space::new().width(Length::Fill),
        text(badge).size(16).color(accent),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn stat_row<'a>(label: impl Into<String>, value: String) -> Element<'a, Message> {
    row![
        text(label.into())
            .size(13)
            .color(Color::from_rgb(0.62, 0.67, 0.74)),
        Space::new().width(Length::Fill),
        text(value).size(13),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn overview_view(state: &AppState) -> Element<'_, Message> {
    let cpu_card = card(
        column![
            card_header(
                "CPU",
                format!("{:.1}%", state.processor.usage),
                Color::from_rgb(0.35, 0.72, 1.0),
            ),
            progress_bar(0.0..=100.0, state.processor.usage),
            rule::horizontal(1),
            stat_row("Brand", state.processor.brand.clone()),
            stat_row("Vendor", state.processor.vendor.clone()),
            stat_row("Frequency", format!("{} MHz", state.processor.frequency)),
        ]
        .spacing(10),
    );

    let gpu_card = if state.gpu.available {
        let vram_pct = if state.gpu.total_vram > 0 {
            sanitize_pct((state.gpu.used_vram as f32 / state.gpu.total_vram as f32) * 100.0)
        } else {
            0.0
        };
        let temp_text = if state.gpu.temperature_mc > 0 {
            format!("{:.1} °C", state.gpu.temperature_mc as f32 / 1000.0)
        } else {
            "N/A".to_owned()
        };

        card(
            column![
                card_header(
                    "GPU",
                    format!("{}%", state.gpu.load_pct),
                    Color::from_rgb(0.45, 0.88, 0.58),
                ),
                progress_bar(0.0..=100.0, state.gpu.load_pct as f32),
                rule::horizontal(1),
                stat_row("Model", state.gpu.model.clone()),
                stat_row("Vendor", state.gpu.vendor.clone()),
                stat_row(
                    "VRAM",
                    format!(
                        "{:.2} / {:.2} GB ({:.0}%)",
                        state.gpu.used_vram as f32 / GB,
                        state.gpu.total_vram as f32 / GB,
                        vram_pct
                    ),
                ),
                stat_row("Temperature", temp_text),
            ]
            .spacing(10),
        )
    } else {
        card(
            column![
                card_header("GPU", "N/A".to_owned(), Color::from_rgb(0.62, 0.67, 0.74)),
                rule::horizontal(1),
                text("No supported GPU detected.")
                    .size(13)
                    .color(Color::from_rgb(0.62, 0.67, 0.74)),
            ]
            .spacing(10),
        )
    };

    let mem_pct = if state.ram.total_memory > 0.0 {
        sanitize_pct((state.ram.used_memory / state.ram.total_memory) * 100.0)
    } else {
        0.0
    };

    let memory_card = card(
        column![
            card_header(
                "Memory (RAM)",
                format!("{:.1}%", mem_pct),
                Color::from_rgb(0.80, 0.58, 1.0),
            ),
            progress_bar(0.0..=100.0, mem_pct),
            rule::horizontal(1),
            stat_row("Used", format!("{:.2} GB", state.ram.used_memory / GB)),
            stat_row("Free", format!("{:.2} GB", state.ram.free_memory / GB)),
            stat_row("Total", format!("{:.2} GB", state.ram.total_memory / GB)),
        ]
        .spacing(10),
    );

    let disk_used = (state.disk.total_space - state.disk.available_space).max(0.0);
    let disk_pct = if state.disk.total_space > 0.0 {
        sanitize_pct((disk_used / state.disk.total_space) * 100.0)
    } else {
        0.0
    };

    let storage_card = card(
        column![
            card_header(
                "Storage",
                format!("{:.1}%", disk_pct),
                Color::from_rgb(1.0, 0.72, 0.35),
            ),
            progress_bar(0.0..=100.0, disk_pct),
            rule::horizontal(1),
            stat_row("Used", format!("{:.1} GB", disk_used / GB)),
            stat_row(
                "Available",
                format!("{:.1} GB", state.disk.available_space / GB),
            ),
            stat_row("Total", format!("{:.1} GB", state.disk.total_space / GB)),
        ]
        .spacing(10),
    );

    let network_card = card(
        column![
            card_header(
                "Network",
                format!("{} ifaces", state.network.interfaces.len()),
                Color::from_rgb(0.32, 0.85, 0.85),
            ),
            rule::horizontal(1),
            stat_row(
                "Download",
                format_speed(state.network.download_bytes_per_sec),
            ),
            stat_row("Upload", format_speed(state.network.upload_bytes_per_sec)),
            stat_row("Total RX", format_memory(state.network.total_received)),
        ]
        .spacing(10),
    );

    let sensors_card = card(
        column![
            card_header(
                "Hardware Sensors",
                format!("{} sensors", state.sensors.readings.len()),
                Color::from_rgb(1.0, 0.48, 0.48),
            ),
            rule::horizontal(1),
            stat_row("CPU Temp", format_temp(state.sensors.cpu_temp_c)),
            stat_row("GPU Temp", format_temp(state.sensors.gpu_temp_c)),
            stat_row("Fan Speed", format_fan(state.sensors.fan_rpm)),
        ]
        .spacing(10),
    );

    let process_card = card(
        column![
            card_header(
                "Current Process",
                format!("PID {}", state.process.process_id),
                Color::from_rgb(0.62, 0.67, 0.74),
            ),
            rule::horizontal(1),
            row![
                container(stat_row("Name", state.process.process_name.clone())).width(Length::Fill),
                Space::new().width(24),
                container(stat_row(
                    "Memory",
                    format!("{:.1} MB", state.process.process_memory / 1024.0 / 1024.0),
                ))
                .width(Length::Fill),
            ],
        ]
        .spacing(10),
    );

    column![
        column![
            text("System Overview").size(24),
            text("Real-time hardware & resource telemetry")
                .size(13)
                .color(Color::from_rgb(0.58, 0.63, 0.70)),
        ]
        .spacing(4),
        row![cpu_card, gpu_card].spacing(16),
        row![memory_card, storage_card].spacing(16),
        row![network_card, sensors_card].spacing(16),
        process_card,
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn gpu_view(gpu: &GpuState) -> Element<'_, Message> {
    if !gpu.available {
        return column![
            text("GPU Information").size(24),
            card(
                text("No supported GPU detected.")
                    .size(14)
                    .color(Color::from_rgb(0.62, 0.67, 0.74)),
            ),
        ]
        .spacing(16)
        .width(Length::Fill)
        .into();
    }

    let vram_pct = if gpu.total_vram > 0 {
        sanitize_pct((gpu.used_vram as f32 / gpu.total_vram as f32) * 100.0)
    } else {
        0.0
    };
    let temp_text = if gpu.temperature_mc > 0 {
        format!("{:.1} °C", gpu.temperature_mc as f32 / 1000.0)
    } else {
        "N/A".to_owned()
    };

    column![
        text("GPU Information").size(24),
        card(
            column![
                card_header(
                    "Adapter",
                    format!("{}%", gpu.load_pct),
                    Color::from_rgb(0.45, 0.88, 0.58),
                ),
                progress_bar(0.0..=100.0, gpu.load_pct as f32),
                rule::horizontal(1),
                stat_row("Model", gpu.model.clone()),
                stat_row("Vendor", gpu.vendor.clone()),
                stat_row("Family", gpu.family.clone()),
                stat_row("Temperature", temp_text),
            ]
            .spacing(10),
        ),
        card(
            column![
                card_header(
                    "Video Memory (VRAM)",
                    format!("{:.1}%", vram_pct),
                    Color::from_rgb(0.35, 0.72, 1.0),
                ),
                progress_bar(0.0..=100.0, vram_pct),
                rule::horizontal(1),
                stat_row("Used VRAM", format!("{:.2} GB", gpu.used_vram as f32 / GB)),
                stat_row("Total VRAM", format!("{:.2} GB", gpu.total_vram as f32 / GB)),
            ]
            .spacing(10),
        ),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn cpu_cores_view(sys: &System) -> Element<'_, Message> {
    let global = sanitize_pct(sys.global_cpu_usage());
    let cores = sys.cpus().iter().enumerate().map(|(i, cpu)| {
        let usage = sanitize_pct(cpu.usage());
        row![
            text(format!("Core {i}")).width(80),
            progress_bar(0.0..=100.0, usage),
            text(format!("{usage:.1}%")).width(60),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    });

    column![
        text("Per-core CPU Usage").size(24),
        card(
            column![
                card_header(
                    "Global CPU",
                    format!("{global:.1}%"),
                    Color::from_rgb(0.35, 0.72, 1.0),
                ),
                progress_bar(0.0..=100.0, global),
            ]
            .spacing(10),
        ),
        card(column(cores).spacing(8).width(Length::Fill)),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn memory_and_disk_view<'a>(state: &'a AppState, disks: &'a Disks) -> Element<'a, Message> {
    let mem_pct = if state.ram.total_memory > 0.0 {
        sanitize_pct((state.ram.used_memory / state.ram.total_memory) * 100.0)
    } else {
        0.0
    };

    let disk_rows = disks.iter().map(|disk| {
        let total = disk.total_space() as f32;
        let avail = disk.available_space() as f32;
        let used = (total - avail).max(0.0);
        let pct = if total > 0.0 {
            sanitize_pct((used / total) * 100.0)
        } else {
            0.0
        };
        column![
            stat_row(
                format!(
                    "{} ({})",
                    disk.mount_point().display(),
                    disk.name().to_string_lossy()
                ),
                format!("{:.1} / {:.1} GB ({:.1}%)", used / GB, total / GB, pct),
            ),
            progress_bar(0.0..=100.0, pct),
        ]
        .spacing(6)
        .width(Length::Fill)
        .into()
    });

    column![
        text("Memory & Disk").size(24),
        card(
            column![
                card_header(
                    "RAM",
                    format!("{:.1}%", mem_pct),
                    Color::from_rgb(0.80, 0.58, 1.0),
                ),
                progress_bar(0.0..=100.0, mem_pct),
                rule::horizontal(1),
                stat_row("Used", format!("{:.2} GB", state.ram.used_memory / GB)),
                stat_row("Free", format!("{:.2} GB", state.ram.free_memory / GB)),
                stat_row("Total", format!("{:.2} GB", state.ram.total_memory / GB)),
            ]
            .spacing(10),
        ),
        card(
            column![
                text("Disks").size(16),
                rule::horizontal(1),
                column(disk_rows).spacing(12).width(Length::Fill),
            ]
            .spacing(10),
        ),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn format_memory(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const GB_F64: f64 = MB * 1024.0;
    if bytes as f64 >= GB_F64 {
        format!("{:.2} GB", bytes as f64 / GB_F64)
    } else if bytes as f64 >= MB {
        format!("{:.1} MB", bytes as f64 / MB)
    } else {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    }
}

fn format_speed(bytes_per_sec: f64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB_S: f64 = MB * 1024.0;
    let bps = bytes_per_sec.max(0.0);
    if bps >= GB_S {
        format!("{:.2} GB/s", bps / GB_S)
    } else if bps >= MB {
        format!("{:.2} MB/s", bps / MB)
    } else if bps >= KB {
        format!("{:.1} KB/s", bps / KB)
    } else {
        format!("{:.0} B/s", bps)
    }
}

fn format_temp(temp_c: Option<f32>) -> String {
    match temp_c {
        Some(t) => format!("{t:.1} °C"),
        None => "N/A".to_owned(),
    }
}

fn format_fan(fan_rpm: Option<u32>) -> String {
    match fan_rpm {
        Some(rpm) => format!("{rpm} RPM"),
        None => "N/A".to_owned(),
    }
}

fn network_view(network: &NetworkState) -> Element<'_, Message> {
    let iface_rows = network.interfaces.iter().map(|iface| {
        card(
            column![
                card_header(
                    &iface.name,
                    format!("↓ {}  ↑ {}", format_speed(iface.rx_bytes_per_sec), format_speed(iface.tx_bytes_per_sec)),
                    Color::from_rgb(0.32, 0.85, 0.85),
                ),
                rule::horizontal(1),
                stat_row("Download Speed", format_speed(iface.rx_bytes_per_sec)),
                stat_row("Upload Speed", format_speed(iface.tx_bytes_per_sec)),
                stat_row("Total Downloaded", format_memory(iface.total_rx)),
                stat_row("Total Uploaded", format_memory(iface.total_tx)),
            ]
            .spacing(8),
        )
    });

    column![
        text("Network Monitoring").size(24),
        row![
            card(
                column![
                    card_header(
                        "Download Speed",
                        format_speed(network.download_bytes_per_sec),
                        Color::from_rgb(0.35, 0.72, 1.0),
                    ),
                    rule::horizontal(1),
                    stat_row("Total Received", format_memory(network.total_received)),
                ]
                .spacing(10),
            ),
            card(
                column![
                    card_header(
                        "Upload Speed",
                        format_speed(network.upload_bytes_per_sec),
                        Color::from_rgb(0.45, 0.88, 0.58),
                    ),
                    rule::horizontal(1),
                    stat_row("Total Transmitted", format_memory(network.total_transmitted)),
                ]
                .spacing(10),
            ),
        ]
        .spacing(16),
        column(iface_rows).spacing(12).width(Length::Fill),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn sensors_view(sensors: &SensorsState) -> Element<'_, Message> {
    let readings_content: Element<'_, Message> = if sensors.readings.is_empty() {
        text("No additional hardware sensors exposed by the OS.")
            .size(13)
            .color(Color::from_rgb(0.62, 0.67, 0.74))
            .into()
    } else {
        let rows = sensors.readings.iter().map(|r| {
            let max_str = r
                .max_c
                .map(|m| format!(" (max {m:.1} °C)"))
                .unwrap_or_default();
            stat_row(
                r.label.clone(),
                format!("{}{}", format_temp(r.temp_c), max_str),
            )
        });
        column(rows).spacing(8).width(Length::Fill).into()
    };

    column![
        text("Hardware Sensors").size(24),
        row![
            card(
                column![
                    card_header(
                        "CPU Temperature",
                        format_temp(sensors.cpu_temp_c),
                        Color::from_rgb(1.0, 0.48, 0.48),
                    ),
                ]
                .spacing(8),
            ),
            card(
                column![
                    card_header(
                        "GPU Temperature",
                        format_temp(sensors.gpu_temp_c),
                        Color::from_rgb(1.0, 0.72, 0.35),
                    ),
                ]
                .spacing(8),
            ),
            card(
                column![
                    card_header(
                        "Fan Speed",
                        format_fan(sensors.fan_rpm),
                        Color::from_rgb(0.32, 0.85, 0.85),
                    ),
                ]
                .spacing(8),
            ),
        ]
        .spacing(16),
        card(
            column![
                text("All Detected Sensors").size(16),
                rule::horizontal(1),
                readings_content,
            ]
            .spacing(10),
        ),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn processes_view(sys: &System, sort_by: ProcessSort) -> Element<'_, Message> {
    let total_count = sys.processes().len();
    let mut procs: Vec<_> = sys.processes().iter().collect();

    match sort_by {
        ProcessSort::Memory => procs.sort_by(|a, b| b.1.memory().cmp(&a.1.memory())),
        ProcessSort::Cpu => procs.sort_by(|a, b| {
            b.1.cpu_usage()
                .partial_cmp(&a.1.cpu_usage())
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        ProcessSort::Name => procs.sort_by(|a, b| {
            a.1.name()
                .to_string_lossy()
                .to_lowercase()
                .cmp(&b.1.name().to_string_lossy().to_lowercase())
        }),
    }

    let header = row![
        text("PID").size(14).width(70),
        text("Name").size(14).width(Length::Fill),
        text("CPU %").size(14).width(80),
        text("Memory").size(14).width(100),
    ]
    .spacing(12)
    .padding([4, 8]);

    let rows = procs.into_iter().take(150).map(|(pid, proc_info)| {
        let cpu = if proc_info.cpu_usage().is_finite() {
            proc_info.cpu_usage().max(0.0)
        } else {
            0.0
        };
        row![
            text(pid.as_u32().to_string())
                .size(13)
                .color(Color::from_rgb(0.62, 0.67, 0.74))
                .width(70),
            text(proc_info.name().to_string_lossy().into_owned())
                .size(13)
                .width(Length::Fill),
            text(format!("{cpu:.1}%")).size(13).width(80),
            text(format_memory(proc_info.memory())).size(13).width(100),
        ]
        .spacing(12)
        .padding([4, 8])
        .align_y(Alignment::Center)
        .into()
    });

    column![
        row![
            text(format!("Processes ({total_count})"))
                .size(24)
                .width(Length::Fill),
            row![
                text("Sort:").size(13),
                sort_button("Memory", ProcessSort::Memory, sort_by),
                sort_button("CPU", ProcessSort::Cpu, sort_by),
                sort_button("Name", ProcessSort::Name, sort_by),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
        card(
            column![
                header,
                rule::horizontal(1),
                column(rows).spacing(4).width(Length::Fill),
            ]
            .spacing(6),
        ),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}
