mod calendar;
mod tray;

use calendar::CalendarClient;
use tray::TrayHandler;
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::TrayIconEvent;
use muda::MenuEvent;
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");

    let event_loop = EventLoopBuilder::new().build();
    
    // We'll initialize the tray handler first
    let mut tray_handler = TrayHandler::new()?;
    
    let calendar_path = "credentials.json";
    let (tx, mut rx) = tokio::sync::mpsc::channel(10);
    
    // Initial loading message
    tray_handler.update_menu(&[])?;

    let calendar_client = if std::path::Path::new(calendar_path).exists() {
        match CalendarClient::new(calendar_path).await {
            Ok(client) => Some(std::sync::Arc::new(client)),
            Err(e) => {
                eprintln!("Failed to initialize calendar client: {}", e);
                None
            }
        }
    } else {
        eprintln!("credentials.json not found.");
        None
    };

    let client_clone = calendar_client.clone();
    let tx_clone = tx.clone();
    
    // Spawn task for periodic updates
    tokio::spawn(async move {
        loop {
            if let Some(ref client) = client_clone {
                if let Ok(events) = client.get_upcoming_events().await {
                    let _ = tx_clone.send(events).await;
                }
            }
            tokio::time::sleep(Duration::from_secs(600)).await;
        }
    });

    let menu_channel = MenuEvent::receiver();
    let tray_channel = TrayIconEvent::receiver();
    let mut last_animation = Instant::now();
    let animation_interval = Duration::from_millis(300);

    event_loop.run(move |_event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(50));

        // Animation step
        if last_animation.elapsed() >= animation_interval {
            tray_handler.step_animation();
            last_animation = Instant::now();
        }

        // Consume all available updates from the channel
        while let Ok(events) = rx.try_recv() {
            let _ = tray_handler.update_menu(&events);
        }

        // Handle menu events
        if let Ok(event) = menu_channel.try_recv() {
            if event.id.0 == "quit" {
                *control_flow = ControlFlow::Exit;
            } else if event.id.0 == "refresh" {
                let client_clone = calendar_client.clone();
                let tx_clone = tx.clone();
                tokio::spawn(async move {
                    if let Some(ref client) = client_clone {
                        if let Ok(events) = client.get_upcoming_events().await {
                            let _ = tx_clone.send(events).await;
                        }
                    }
                });
            }
        }

        // Handle tray events
        if let Ok(_event) = tray_channel.try_recv() {
            // Future interaction
        }
    });
}
