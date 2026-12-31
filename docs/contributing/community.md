# Community, Governance, and Recognition

## Built With the Cookbook

We showcase **10+ real production projects** built using the Soroban Cookbook in
our [Showcase](../../SHOWCASE.md). It includes featured projects, case studies, and a
developer-support section for anyone building on Soroban.

**Built a project with the cookbook?** Open a pull request that adds your project
to `SHOWCASE.md` (name, repo link, one-line description, and which cookbook
patterns you used). This also helps us keep the Phase 8 "#441: 10+ Projects Built"
milestone current.



## Ecosystem Partnerships

We collaborate with other Soroban projects so the patterns documented here are
shaped by the teams actually shipping contracts. The full picture — partner
projects, active collaborations, joint content, cross-promotion, and how to join
— lives in [docs/ecosystem-partnerships.md](../ecosystem-partnerships.md).

For information about our outreach to the Stellar Development Foundation, see [docs/stellar-foundation-contact.md](../stellar-foundation-contact.md).

**Current collaboration tracks:**

| Collaboration | What it produces |
|---|---|
| Streaming payments (SoroStream, StellarStream) | Shared storage trade-off case study for stream state |
| NFT marketplace (soroban-nft-marketplace) | Reviewed [NFT patterns](../nft-patterns.md), [NFT best practices](../nft-best-practices.md), and escrow guidance |
| Explorer and verification (soroban-verify, Soroban Smart Block Explorer) | Corrected [deployment](../../book/src/guides/deployment.md) and upgrade guidance |
| Oracle safety (soroban-oracle-safety) | Staleness and sanity-bound guidance in the oracle examples |
| Wallet stack (astroid) | Integration notes in the [wallet integration guide](../wallet-integration.md) |
| Monthly community call | Demos, Q&A, and announcements on the [governance cadence](../../GOVERNANCE/) |

**Cross-promotion is reciprocal:** we list a project and describe precisely which
cookbook patterns it uses, and we ask for exactly one thing in return — a line in
your README linking to the page you used. Any project can ask to be removed from
all listings and we will remove it in the next pull request.

**Want to collaborate?** Open an issue describing your project, which cookbook
pages you used, and whether you want a case study, a documentation review, or a
demo slot on the monthly call. See
[How to propose a partnership](../ecosystem-partnerships.md#7-how-to-propose-a-partnership).
For institutions, protocols, and developer tool providers seeking formal collaboration, review our
[Formal Partnership Proposal Framework](../formal-partnership-proposal.md), which details qualification criteria, mutual commitments, and an executable MOU template.



## Featured Projects

We feature the first projects built with the cookbook, each with a case study, a
runnable demo, and an interview. The full page lives in
[docs/featured-projects.md](../featured-projects.md).

| # | Project | Focus |
|---|---|---|
| 1 | [SoroStream](https://github.com/SoroStream/sorostream-contracts) | Storage-type trade-offs under a rent budget |
| 2 | [soroban-nft-marketplace](https://github.com/waveforge-labs/soroban-nft-marketplace) | Escrow authorization in marketplace settlement |
| 3 | [soroban-verify](https://github.com/SorobanVerify/soroban-verify) | Reproducible deployments and contract verification |
| 4 | [Micopay Protocol](https://github.com/Micopay/micopay-protocol) | Balances that survive TTL expiry |
| 5 | [astroid](https://github.com/ASTROIDX556) | One error vocabulary across contract, SDK, API, and UI |

**Promotion is scheduled:** a weekly demo clip, a monthly case study or interview
published on the [monthly call](../../GOVERNANCE/), and a re-check of each promoted
link every release. Any project can ask to be removed from all listings.

**Want to be featured?** Build something that ships a Soroban contract, tell us
which cookbook pages you used, and we will write the case study and schedule the
demo slot. See
[How a project gets featured](../featured-projects.md#7-how-a-project-gets-featured).



## Feedback System

We have implemented a comprehensive feedback system to collect and manage input from our community. The system is located in the `docs/feedback-system/` directory.

### How to Provide Feedback

1. **Use the Feedback Form**: Copy the template from `docs/feedback-system/forms/feedback-form-template.md` and fill it out.
2. **Submit via GitHub**: Create an issue or pull request with your feedback.
3. **Participate in Surveys**: Copy and fill out our [Community Survey Template](../feedback-system/surveys/USER_SURVEY_TEMPLATE.md) or join external survey links.

### Community & Feedback Channels

To make providing feedback as easy and integrated as possible, you can access the following channels:
- **Quarterly Surveys**: We run regular user surveys to gather structured feedback on cookbook clarity, missing examples, and environment setup ease. See our [User Surveys Documentation & Process](../feedback-system/surveys/README.md).
- **Google Forms Survey**: Submit quick structured feedback online via our [Google Forms Survey Link](https://forms.google.com/soroban-cookbook-community-survey).
- **GitHub Discussions**: Share ideas and participate in community polls in the [Discussions Forums](https://github.com/gloriaibrahim2002-blip/Soroban-Cookbook-/discussions).
- **Discord Community**: Chat live with maintainers and other Soroban developers in the `#soroban` channel on [Stellar Discord](https://discord.gg/stellardev).

### Review Process

All feedback and contributions go through our review process:
1. Initial acknowledgment within 2 business days
2. Content and quality review
3. Decision and communication
4. Action tracking and implementation

### Action Tracking

We track all feedback-driven actions using:
- GitHub Issues for individual tasks
- Project boards for status visualization
- Regular status updates in our community channels

### Communication

We commit to:
- Acknowledging all feedback within 2 business days
- Providing regular status updates
- Closing the loop on all submitted feedback

For more details, see the [Feedback System Documentation](../feedback-system/README.md).



## Monthly Community Call Governance

The Soroban Cookbook runs monthly community calls to share progress, demo examples, and answer questions. All call templates and governance documents are maintained in the [GOVERNANCE/](../../GOVERNANCE/) directory (start with the [governance overview](../../GOVERNANCE/README.md); it is also published in the book under Community → Governance):

### Infrastructure

- [Infrastructure Setup](../../GOVERNANCE/infrastructure-setup.md) — video platform (Jitsi Meet), calendar, registration, and recording configuration
- [Calendar (ICS)](../../GOVERNANCE/calendar/soroban-cookbook-community-call.ics) — importable recurring event (first Tuesday, 16:00 UTC)
- [Registration Guide](../../GOVERNANCE/registration/README.md) — GitHub Discussions RSVP form and workflow
- [Recording Workflow](../../GOVERNANCE/recording/README.md) — recording, captioning, upload, and archival

### Process Templates & Guides

- **Schedule:** First Tuesday of every month at 16:00 UTC. Subscribe to the [monthly community call calendar](https://raw.githubusercontent.com/Soroban-Cookbook/Soroban-Cookbook-/main/GOVERNANCE/monthly-community-call.ics); calendar apps convert the UTC time to your local time and include reminders one week and one day before each call.
- **Join details:** The call platform and join link are announced for each event and added to the calendar when confirmed. Announcements include local-time conversions; schedule changes are announced at least 30 days ahead.
- [Agenda Template](../../GOVERNANCE/monthly-call-agenda-template.md)
- [Format Guidelines](../../GOVERNANCE/monthly-call-format-guidelines.md)
- [Moderation Guide](../../GOVERNANCE/monthly-call-moderation-guide.md)
- [Q&A Process](../../GOVERNANCE/monthly-call-qa-process.md)
- [Follow-up Process](../../GOVERNANCE/monthly-call-followup-process.md)
- [Community Call Archive](../../GOVERNANCE/notes/README.md) — searchable notes, recordings, transcripts, and action items

**To join the next call:** Subscribe to the [calendar](../../GOVERNANCE/calendar/soroban-cookbook-community-call.ics) and watch [GitHub Discussions](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/discussions) for the monthly RSVP thread.

To propose a topic, moderate a session, or improve the process, open an issue or pull request in this repository.



## First Workshop

We are planning a hands-on workshop, *Build Your First Soroban Contracts*, for
developers new to Soroban. The plan covers the agenda (built on the basics and
token examples in this repository), registration, delivery, and the follow-up
checklist. The date and platform are announced in the plan once they are set.

- [Workshop Plan](../workshop-plan.md)

To volunteer as a facilitator or helper, or to suggest a topic, open an issue or
a pull request against the plan.



## Roadmap Input Process

The Soroban Cookbook has a structured process for community members to propose additions to the project roadmap. See [docs/roadmap-input-process.md](../roadmap-input-process.md) for:

- How to submit roadmap proposals (GitHub Discussions, issues, community calls)
- The review and triage process
- How community votes work
- The quarterly update cadence

---



## 🏆 Recognition System

Your name is added to the "Everyone Who Has Contributed" list in
[CONTRIBUTORS.md](../../CONTRIBUTORS.md) and to the book's
[Contributors](../../book/src/contributors.md) page when maintainers regenerate
them. Both lists are built from Git history with
`scripts/generate-contributors.sh`, so commit with an
email linked to your GitHub account (or your GitHub noreply address) to get a
profile link. To regenerate locally:

```bash
./scripts/generate-contributors.sh CONTRIBUTORS.md   # updates only the marked section
./scripts/generate-contributors.sh                   # rewrites book/src/contributors.md
```

Tiers and awards are covered in the [recognition system](../recognition-system.md).



## 📊 Community Metrics

The Soroban Cookbook tracks community health transparently so contributors can see
the impact of their work and maintainers can identify friction early.

| Resource | Description |
|---|---|
| [Community Metrics](../community-metrics.md) | Full metric definitions, targets, and alert thresholds |
| [Community Dashboard](../community-dashboard.md) | Rolling weekly data table + monthly narrative reports |
| [Documentation Metrics](../documentation-metrics.md) | Page views, search queries, popular content, user paths |

### What We Track

- **Growth** — new contributors, stars, forks, unique clone traffic
- **Engagement** — issue response time, PR review velocity, discussion activity
- **Content Quality** — CI pass rate, test coverage, Clippy warnings
- **Community Health** — bus factor, contributor retention, CoC incidents
- **Documentation** — page views, search queries, popular content, user paths, feedback submissions, satisfaction scores

### Documentation Analytics

The project uses privacy-respecting analytics to understand how developers
use the documentation:

- **mdBook** — `book/analytics.js` tracks page views, search queries, and user paths
- **Webapp** — `webapp/src/lib/analytics.ts` tracks page views and search queries

Both scripts are cookie-free, PII-free, respect Do-Not-Track, and use
`navigator.sendBeacon` for non-blocking data transmission. See the
[privacy section](../documentation-metrics.md#privacy--data-handling) of
the documentation metrics dashboard for full details.

### How You Contribute to the Numbers

Every merged PR, answered issue, and submitted feedback form flows into these metrics
and feeds the [Recognition System](../recognition-system.md). You can:

- Participate in quarterly satisfaction surveys (announced in GitHub Discussions).
- Flag data anomalies by opening an issue tagged `metrics-anomaly`.
- Propose new metrics in a GitHub Discussion under the `Ideas` category.

---
