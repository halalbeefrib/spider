enum Priority {
    HIGH,
    NORMAL,
    MEDIUM,
}

#[derive(debug)]
struct SpiderItem {
    priority: Priority,
    content: String,
}

impl SpiderItem {
    fn new(priority: Priority, content: String) -> Self {
        Self { priority, content }
    }
}
