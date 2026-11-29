use iced::widget::{button, column, container, row, text};
use iced::{time, Element, Length, Subscription};
use std::time::Duration;
use sysinfo::System;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Overview,
    Cpu,
    Memory,
}

#[derive(Debug, Clone)]
enum Message {
    Navigate(Page),
    Tick,
}

struct App {
    page: Page,
    sys: System,
}

impl Default for App {
    fn default() -> Self {
        let mut sys = System::new_all().expect("failed to initialize system information");
        sys.refresh_all();
        Self {
            page: Page::default(),
            sys,
        }
    }
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Navigate(p) => self.page = p,
            Message::Tick => self.sys.refresh_all(),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn view(&self) -> Element<'_, Message> {
        let sidebar = column![
            nav_button("Обзор", Page::Overview, self.page),
            nav_button("CPU", Page::Cpu, self.page),
            nav_button("Память", Page::Memory, self.page),
        ]
        .spacing(8)
        .width(160);

        let content = match self.page {
            Page::Overview => overview_view(&self.sys),
            Page::Cpu => cpu_view(&self.sys),
            Page::Memory => memory_view(&self.sys),
        };

        row![
            container(sidebar).padding(12),
            container(content).width(Length::Fill).padding(16),
        ]
        .spacing(16)
        .into()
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

fn overview_view(sys: &System) -> Element<'_, Message> {
    column![
        text("Overview").size(20),
        text(format!("CPU: {:.1}%", sys.global_cpu_usage())),
        text(format!(
            "RAM: {} / {} MB",
            sys.used_memory() / 1_048_576,
            sys.total_memory() / 1_048_576
        )),
    ]
    .spacing(6)
    .into()
}

fn cpu_view(sys: &System) -> Element<'_, Message> {
    text(format!("CPU: {:.1}%", sys.global_cpu_usage())).into()
}

fn memory_view(sys: &System) -> Element<'_, Message> {
    text(format!("Used: {} MB", sys.used_memory() / 1_048_576)).into()
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("Terminal")
        .subscription(App::subscription)
        .run()
}