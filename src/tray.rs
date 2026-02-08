use muda::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder};
use google_calendar3::api::Event;


pub struct TrayHandler {
    tray: TrayIcon,
    menu: Menu,
    full_title: String,
    scroll_index: usize,
}

const MAX_LEN: usize = 16;

impl TrayHandler {
    pub fn new() -> anyhow::Result<Self> {
        let menu = Menu::new();
        
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_tooltip("Google Calendar Events")
            .build()?;

        let mut instance = Self { 
            tray, 
            menu,
            full_title: String::from("No events"),
            scroll_index: 0,
        };
        instance.update_menu(&[])?;
        Ok(instance)
    }

    pub fn step_animation(&mut self) {
        if self.full_title.chars().count() <= MAX_LEN {
            let _ = self.tray.set_title(Some(self.full_title.clone()));
            return;
        }

        // Rolling animation
        // We append a separator so it's clear where it ends/starts
        let display_text = format!("{} --- ", self.full_title);
        let chars: Vec<char> = display_text.chars().collect();
        let len = chars.len();
        
        let mut scroll_text = String::new();
        for i in 0..MAX_LEN {
            scroll_text.push(chars[(self.scroll_index + i) % len]);
        }
        
        let _ = self.tray.set_title(Some(scroll_text));
        self.scroll_index = (self.scroll_index + 1) % len;
    }

    pub fn update_menu(&mut self, events: &[Event]) -> anyhow::Result<()> {
        let menu = Menu::new();
        let mut raw_title = String::from("No events");

        if events.is_empty() {
            menu.append(&MenuItem::with_id("status", "No upcoming events", false, None))?;
        } else {
            menu.append(&MenuItem::with_id("status", "Upcoming Events:", false, None))?;
            menu.append(&PredefinedMenuItem::separator())?;

            for (i, event) in events.iter().enumerate() {
                let summary = event.summary.as_deref().unwrap_or("(No Title)");
                let start_date_time = event.start.as_ref().and_then(|t| t.date_time.as_ref());
                let start_date = event.start.as_ref().and_then(|t| t.date.as_ref());

                let label = if let Some(dt) = start_date_time {
                    let dt_local = dt.with_timezone(&chrono::Local);
                    let formatted_time = dt_local.format("%H:%M").to_string();
                    
                    if i == 0 {
                        raw_title = format!("{} {}", formatted_time, summary);
                    }
                    
                    format!("{} - {}", formatted_time, summary)
                } else if let Some(_d) = start_date {
                    if i == 0 {
                        raw_title = format!("All-day {}", summary);
                    }
                    format!("All-day - {}", summary)
                } else {
                    if i == 0 {
                        raw_title = summary.to_string();
                    }
                    summary.to_string()
                };

                let item = MenuItem::new(label, true, None);
                menu.append(&item)?;
            }
        }

        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&MenuItem::with_id("refresh", "Refresh", true, None))?;
        menu.append(&MenuItem::with_id("quit", "Quit", true, None))?;

        if self.full_title != raw_title {
            self.full_title = raw_title;
            self.scroll_index = 0;
            // Immediate update for better responsiveness
            if self.full_title.chars().count() <= MAX_LEN {
                let _ = self.tray.set_title(Some(self.full_title.clone()));
            }
        }
        
        self.tray.set_menu(Some(Box::new(menu.clone())));
        self.menu = menu;

        Ok(())
    }
}
