# VireoPlayer Privacy Policy

## Overview
VireoPlayer is a local media player that respects your privacy. We collect no personal data without your explicit consent.

## Collected data
- **User settings**: theme, language, player preferences (stored locally in vireoplayer.sqlite3)
- **Usage statistics**: optional, enabled via the `share_statistics` setting
- **User identifier**: locally generated ID, no external tracking

## Cloud storage
VireoPlayer offers backup connectors to WebDAV, S3 (compatible) or a local folder:
- Backups are encrypted on the application side with your password; the host sees only encrypted data.
- Connector credentials are stored locally and encrypted with the device's identity key.
- VireoPlayer accesses storage only to upload or retrieve the backup you trigger.
- Local network transfer goes through no central server.

## AI providers
AI modules (voice, music, separation, etc.) may use embedded local engines or third-party cloud APIs:
- **Local engines**: all processing stays on your device, no data leaves.
- **Cloud APIs**: you choose to enable a provider; the concerned data (audio, text) is sent to that third party with your explicit consent.
- API keys are encrypted at rest with the local identity key.
- No provider is enabled by default; opt-in is required.
- Configuration resides in Settings > AI Providers.

## User rights
You can:
- Delete your local data at any time via Settings
- Disable statistics sharing
- Uninstall the application (data is removed if chosen)
- Export your playlists and preferences

## Changes to this policy
Updates will be published in the application. Check the About section regularly.

## Contact us
For any privacy question: see the About page in the application.
