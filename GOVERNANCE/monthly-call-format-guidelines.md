# Monthly Call Format Guidelines

These guidelines define the standard format for Soroban Cookbook monthly community calls. Keeping a consistent format reduces friction, improves accessibility, and makes recordings easier to archive and reference.

## Frequency & Scheduling

- **Recurrence:** First Tuesday of every month.
- **Time:** 16:00 UTC year-round. Keeping the time in UTC avoids daylight-saving changes shifting the published start time; calendar apps display the equivalent local time.
- **Duration:** 60 minutes, with a 5-minute buffer after for hallway chat.
- **Calendar:** Subscribe to the [monthly community call calendar](https://raw.githubusercontent.com/Soroban-Cookbook/Soroban-Cookbook-/main/GOVERNANCE/monthly-community-call.ics). It contains the recurring event and calendar reminders seven days and one day before each call. Update the calendar at least 30 days before any schedule change.
- **Time zones:** Include local-time conversions in each announcement and collect attendee feedback. Review participation across regions periodically; announce schedule changes at least 30 days in advance and update the calendar.
- **Meeting link:** The platform and join link are announced with each call and added to the calendar when confirmed.

## Platform Setup

| Requirement | Standard | Notes |
| ----------- | -------- | ----- |
| Video platform | **Jitsi Meet** (`https://meet.jit.si/SorobanCookbookCommunityCall`) | Open-source, browser-based. Supports recording, live captions, and breakout rooms. See [Infrastructure Setup](./infrastructure-setup.md) for configuration details. |
| Audio standards | 16 kHz minimum | Recommend noise suppression and a dedicated broadcast channel for speakers. |
| Closed captions | Live captions for entire call | Jitsi live captions (Vosk) during the call; YouTube auto-captions reviewed within 48 hours after upload. See [Recording Workflow](./recording/README.md). |
| Chat / Q&A | Platform-native chat + GitHub Discussions | Dual-surface queue reduces lost questions. |
| Registration | GitHub Discussions RSVP | Monthly RSVP thread collects timezone and topic info. See [Registration Guide](./registration/README.md). |

## Recording & Accessibility

- Record every call with both video and a separate audio track.
- Add automated and reviewed closed captions within 48 hours.
- Upload to the project's media host and link from the [Community Call Archive](./notes/README.md).
- Provide a transcript or timestamped outline alongside the video.
- All materials must be licensed under the same open license as the repository.

## Promotion Runway

| Timing | Action |
| ------ | ------ |
| 14 days before | Draft commit with agenda and speaker line-up pushed to the repo |
| 10 days before | Announce on Discord, X/Twitter, and GitHub Discussions |
| 5 days before | Publish final agenda and collect questions |
| 7 days before | Calendar reminder; confirm the platform and join link are in the event |
| 1 day before | Calendar reminder and reminder post with direct join link |
| Day of | Last-minute reminder 1 hour before the call |

## Host Roles

Every call needs three named roles:

- **Host (1):** Opens the call, enforces the agenda, manages time.
- **Co-host (1):** Manages platform features (mute, admit, queue), watches chat, raises flags.
- **Note-taker (1):** Captures decisions, action items, and questions for the follow-up document.

Rotate these roles among active contributors each month to share ownership of the call.

## Accessibility Requirements

- Provide agenda and slides at least 48 hours in advance.
- Use high-contrast slides and readable fonts (minimum 24 pt).
- Describe visual content verbally during demos.
- Encourage speakers to identify themselves before speaking for the recording transcript.
- Avoid flashing animations and provide content warnings for sensitive topics.

## Calendar

- **Recurring schedule:** First Tuesday of every month at 16:00 UTC.
- **ICS file:** [calendar/soroban-cookbook-community-call.ics](./calendar/soroban-cookbook-community-call.ics) — import into any calendar client.
- **Time zones:** 11:00 EST, 08:00 PST, 17:00 CET, 01:00+1 JST.

## Registration

- **System:** GitHub Discussions — no external tooling required.
- **Guide:** [registration/README.md](./registration/README.md) — form template and host workflow.

## Recording

- **Workflow:** Jitsi local recording → YouTube upload → caption review → archive in `GOVERNANCE/notes/`.
- **Guide:** [recording/README.md](./recording/README.md) — recording, captioning, upload, and retention policy.

## Cancellation Policy

- If a speaker or host cancels within 72 hours, notify all RSVPs and reschedule immediately.
- If the call cannot proceed, record a short video update and publish notes summarizing what would have been discussed.
