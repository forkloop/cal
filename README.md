# Google Calendar Menu Bar for macOS

A minimalist macOS menu bar application built in Rust that displays your upcoming Google Calendar events.

## Setup Instructions

1.  **Create Google Cloud Project**:
    *   Go to the [Google Cloud Console](https://console.cloud.google.com/).
    *   Create a new project.
    *   Search for "Google Calendar API" and enable it.

2.  **Configure OAuth Consent Screen**:
    *   Go to "APIs & Services" > "OAuth consent screen".
    *   Choose "External" and fill in the required app information.
    *   Add the scope: `.../auth/calendar.readonly`.

3.  **Create Credentials**:
    *   Go to "APIs & Services" > "Credentials".
    *   Click "Create Credentials" > "OAuth client ID".
    *   Select "Desktop app" as the application type.
    *   Download the JSON file and rename it to `credentials.json`.
    *   Place `credentials.json` in the root of this project.

4.  **Run the Application**:
    ```bash
    cargo run
    ```
    *   On the first run, it will open your browser to authorize access.
    *   A `token_cache.json` will be created to store your access token.

## Features

-   Displays upcoming events for the next 24 hours.
-   Auto-refreshes every 5 minutes.
-   Manual refresh option.
-   Minimalist design with a custom icon.
