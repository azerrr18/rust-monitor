use iced::widget::{button, column, container, progress_bar, row, rule, scrollable, text};
use iced::{time, Alignment, Background, Border, Color, Element, Length, Subscription};
use std::time::Duration;
use sysinfo::{Disks, ProcessesToUpdate, System};

#[derive(Debug, Clone, Default)]
struct Processor {
    frequency: u64,
    vendor: String,
    brand: String,
    usage: f32,
}

#[derive(Debug, Clone, Default)]
struct Ram {
    total_memory: u64,
    used_memory: u64,
    free_memory: u64,
}

#[derive(Debug, Clone, Default)]
struct DiskUsage {
    available_space: u64,
    total_space: u64,
}

#[derive(Debug, Clone, Default)]
struct Processes {
    process_id: u64,
    process_name: String,
    process_memory: u64,
}

#[derive(Debug, Clone, Default)]
struct AppState {
    processor: Processor,
    ram: Ram,
    disk: DiskUsage,
    process: Processes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Overview,
    CpuCores,
    MemoryAndDisk,
}

#[derive(Debug, Clone)]
enum Message {
    Navigate(Page),
    Tick,
}

struct App {
    page: Page,
    sys: System,
    disks: Disks,
    state: AppState,
}

impl Default for App {
    fn default() -> Self {
        let sys = System::new_all().expect("failed to init system");
        let disks = Disks::new_with_refreshed_list().expect("failed to init disks");
        let mut app = Self {
            page: Page::default(),
            sys,
            disks,
            state: AppState::default(),
        };
        app.fill_state();
        app
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("System Terminal")
        .subscription(App::subscription)
        .run()
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Navigate(page) => self.page = page,
            Message::Tick => {
                self.sys.refresh_cpu_all();
                self.sys.refresh_memory();
                if let Ok(pid) = sysinfo::get_current_pid() {
                    self.sys
                        .refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                }
                self.disks.refresh(true);
                self.fill_state();
            }
        }
    }

    fn fill_state(&mut self) {
        let s = &mut self.state;

        s.ram.total_memory = self.sys.total_memory();
        s.ram.used_memory = self.sys.used_memory();
        s.ram.free_memory = self.sys.free_memory();

        s.disk.total_space = 0;
        s.disk.available_space = 0;
        for disk in &self.disks {
            s.disk.total_space = s.disk.total_space.saturating_add(disk.total_space());
            s.disk.available_space = s.disk.available_space.saturating_add(disk.available_space());
        }

        s.processor.usage = sanitize_pct(self.sys.global_cpu_usage());
        if let Some(cpu) = self.sys.cpus().first() {
            s.processor.frequency = cpu.frequency();
            s.processor.vendor = cpu.vendor_id().to_owned();
            s.processor.brand = cpu.brand().to_owned();
        }

        if let Ok(pid) = sysinfo::get_current_pid() {
            if let Some(p) = self.sys.process(pid) {
                s.process.process_name = p.name().to_string_lossy().into_owned();
                s.process.process_id = pid.as_u32() as u64;
                s.process.process_memory = p.memory();
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn view(&self) -> Element<'_, Message> {
        let sidebar = container(
            column![
                text("System Terminal").size(18),
                rule::horizontal(1),
                nav_button("Overview", Page::Overview, self.page),
                nav_button("CPU Cores", Page::CpuCores, self.page),
                nav_button("Memory & Disk", Page::MemoryAndDisk, self.page),
            ]
            .spacing(8)
            .width(Length::Fill),
        )
        .width(180)
        .height(Length::Fill)
        .padding(12)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(0.12, 0.13, 0.16))),
            border: Border {
                color: Color::from_rgb(0.22, 0.24, 0.28),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });

        let content: Element<'_, Message> = match self.page {
            Page::Overview => overview_view(&self.state),
            Page::CpuCores => cpu_cores_view(&self.sys),
            Page::MemoryAndDisk => memory_and_disk_view(&self.state, &self.disks),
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
            .padding(16)
        ]
        .into()
    }
}

fn nav_button(label: &str, page: Page, active: Page) -> Element<'_, Message> {
    let is_active = page == active;
    button(text(label))
        .width(Length::Fill)
        .style(if is_active {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::Navigate(page))
        .into()
}

fn sanitize_pct(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

fn overview_view(state: &AppState) -> Element<'_, Message> {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    column![
        text("System Overview").size(20),
        text(format!("CPU brand: {}", state.processor.brand)),
        text(format!("CPU vendor: {}", state.processor.vendor)),
        text(format!("CPU frequency: {} MHz", state.processor.frequency)),
        text(format!("CPU usage: {:.1}%", state.processor.usage)),
        text(format!("Memory used: {:.2} GB", state.ram.used_memory as f64 / GB)),
        text(format!("Memory total: {:.2} GB", state.ram.total_memory as f64 / GB)),
        text(format!("Free RAM: {:.2} GB", state.ram.free_memory as f64 / GB)),
        text(format!("Disk available: {:.2} GB", state.disk.available_space as f64 / GB)),
        text(format!("Disk total: {:.2} GB", state.disk.total_space as f64 / GB)),
        text(format!("Process name: {}", state.process.process_name)),
        text(format!("Process ID: {}", state.process.process_id)),
        text(format!("Process memory: {:.1} KB", state.process.process_memory as f64 / 1024.0)),
    ]
    .spacing(6)
    .width(Length::Fill)
    .into()
}

fn cpu_cores_view(sys: &System) -> Element<'_, Message> {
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
        text("Per-core CPU Usage").size(20),
        text(format!("Global CPU usage: {:.1}%", sanitize_pct(sys.global_cpu_usage()))),
        column(cores).spacing(6).width(Length::Fill),
    ]
    .spacing(12)
    .width(Length::Fill)
    .into()
}

fn memory_and_disk_view<'a>(state: &'a AppState, disks: &'a Disks) -> Element<'a, Message> {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let mem_pct = if state.ram.total_memory > 0 {
        sanitize_pct((state.ram.used_memory as f64 / state.ram.total_memory as f64 * 100.0) as f32)
    } else {
        0.0
    };

    let disk_rows = disks.iter().map(|disk| {
        let total = disk.total_space();
        let avail = disk.available_space();
        let used = total.saturating_sub(avail);
        let pct = if total > 0 {
            sanitize_pct((used as f64 / total as f64 * 100.0) as f32)
        } else {
            0.0
        };
        column![
            text(format!(
                "{} ({}) — {:.1} / {:.1} GB ({:.1}%)",
                disk.mount_point().display(),
                disk.name().to_string_lossy(),
                used as f64 / GB,
                total as f64 / GB,
                pct
            )),
            progress_bar(0.0..=100.0, pct),
        ]
        .spacing(4)
        .width(Length::Fill)
        .into()
    });

    column![
        text("Memory").size(20),
        text(format!(
            "Used: {:.2} GB / {:.2} GB ({:.1}%)",
            state.ram.used_memory as f64 / GB,
            state.ram.total_memory as f64 / GB,
            mem_pct
        )),
        progress_bar(0.0..=100.0, mem_pct),
        text("Disks").size(20),
        column(disk_rows).spacing(10).width(Length::Fill),
    ]
    .spacing(12)
    .width(Length::Fill)
    .into()
}