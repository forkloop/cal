use google_calendar3::{api, CalendarHub};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use yup_oauth2::{InstalledFlowAuthenticator, InstalledFlowReturnMethod};
use std::path::Path;

pub struct CalendarClient {
    hub: CalendarHub<HttpsConnector<HttpConnector>>,
}

impl CalendarClient {
    pub async fn new(credentials_path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let secret = yup_oauth2::read_application_secret(credentials_path).await?;

        let auth = InstalledFlowAuthenticator::builder(secret, InstalledFlowReturnMethod::HTTPRedirect)
            .persist_tokens_to_disk("token_cache.json")
            .build()
            .await?;

        let https = HttpsConnectorBuilder::new()
            .with_native_roots()?
            .https_or_http()
            .enable_http1()
            .build();

        let client = Client::builder(hyper_util::rt::TokioExecutor::new()).build(https);

        let hub = CalendarHub::new(client, auth);
        Ok(Self { hub })
    }

    pub async fn get_upcoming_events(&self) -> anyhow::Result<Vec<api::Event>> {
        let now = chrono::Utc::now();
        
        // Calculate the start of the day after tomorrow (i.e., end of tomorrow)
        let end_of_today = now.date_naive();
        let limit_date = end_of_today + chrono::Duration::days(2);
        let time_max = limit_date.and_hms_opt(0, 0, 0).unwrap()
            .and_local_timezone(chrono::Utc).unwrap();
        
        // Fetch events starting from now until the end of tomorrow
        let (_, event_list) = self.hub.events()
            .list("primary")
            .time_min(now)
            .time_max(time_max)
            .max_results(25)
            .single_events(true)
            .order_by("startTime")
            .doit()
            .await?;

        Ok(event_list.items.unwrap_or_default())
    }
}
