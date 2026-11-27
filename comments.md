1)Define what yo want do see in terminal widgeet:
2)Cpu,ram,disk usage
3)active processes and programs
4)Update every 1,5,60 seconds
5)Add extension to save the data as csv or json

..

1)import crates :time,ratatui,widgets
2)tick_rate
3)Struct app sceleton
4)main
5)implicate app
6)run function
--
   column![
        text("Information about the CPU").size(20),
        text(format!("CPU brand: {}", processor.brand)),
        text(format!("CPU vendor: {}", processor.vendor)),
        text(format!("CPU frequency: {} MHz", processor.frequency)),
        text(format!("CPU usage: {:.1}%", processor.usage)),
        button("Refresh").on_press(Message::Refresh),
    ]
    .into()
}

---
let header = row![
    text("Cpu brand").width(100),
    text("Cpu vendor").width(100),
    text("Cpu Frequency").width(50),
    text("Cpu usage").width(50)
    ]
    .spacing(10)
    .padding(10);

    let rows: iced::Element<'_,Message> = processor.(
        column![header].spacing(5),|col,(index,processor)| {
            col.push(row![
                text(processor.brand().to_string()).width(100),
                text(processor.vendor().to_string()).width(100),
                text(processor.frequency()).width(50),
                text(processor.usage()).width(50)
            ].spacing(10)
        .padding(8))
        }
    ).into();

    Scrollable::new(rows).width(Length::Fill).height(Length::Fill).into()