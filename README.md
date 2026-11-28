<div align="center">

# 【 Baru 】

[![English](https://img.shields.io/badge/ENG-English-2379F4?style=for-the-badge)](README.md)
[![Bahasa Indonesia](https://img.shields.io/badge/IDN-Bahasa_Indonesia-555555?style=for-the-badge)](README.id.md)

[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Slint](https://img.shields.io/badge/Slint-2379F4?style=flat-square&logo=slint&logoColor=white)](https://slint.dev/)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue?style=flat-square)](LICENSE)

**Tasks, notes, plans, and whatever else you swear you'll remember.**

</div>

> [!WARNING]
> Baru is still being built, and it's moving from Qt/QML to Rust + Slint. Things are missing, things will change, and the docs may lag behind.

## What is this?

Baru is my open-source desktop productivity app: one place for everyday stuff, set up the way you like it. It won't replace every app you have. It just makes things a bit less scattered.

It's also how I learn native desktop development, modular architecture, and desktop integration with Rust. Turns out "just remember it" doesn't scale.

*Baru* is Indonesian for "new". A fresh start with plenty of room to get better, like me as a developer: there's always something to learn and something better to build.

## The plan

Nothing here is promised as done. A box gets ticked when the thing actually exists.

- **Tasks:** create, edit, finish, and organize them, with priorities and status. Maybe deadlines and categories.
- **Notes:** quick capture, date-based notes, and easy access to the ones you use a lot.
- **Daily planning:** an overview to help pick what to do next.
- **Timers and reminders:** work sessions, scheduled reminders, desktop notifications.
- **Local data:** reliable storage, plus export, import, and backup. The database isn't picked yet.
- **Floating clock:** hours to seconds, with custom time format, font, color, size, opacity, and position.
- **Sticky notes and pinned tasks:** small floating windows you can write in or glance at while working.
- **Widgets:** move, resize, restyle, and have them remember where you left them.

**Optional AI stuff (maybe, later):** your choice of provider with your own API key, voice input and replies, and help with PDFs or text documents. It stays optional, and costs, privacy, and where your data goes should be clearly explained. Apparently a to-do app is no longer allowed to be just a to-do app.

## Tech stack

| Tech | Used for |
|:--|:--|
| Rust | App logic |
| Slint | UI |
| Cargo | Dependencies and builds |
| Nix | Reproducible dev environment |

More libraries get listed once they're actually used. The stack may still change.

## Architecture

This is the planned Cargo workspace. It may change as the code grows.

```text
Baru/
├── apps/
│   └── desktop/                 # App entry point
├── crates/
│   ├── baru-domain/             # Core entities and business rules
│   ├── baru-application/        # Services and use cases
│   ├── baru-infrastructure/     # Storage and external services
│   ├── baru-platform/           # OS integration
│   └── baru-ui/                 # Slint UI
├── assets/                      # fonts, icons, images
├── docs/                        # architecture, development, decisions
├── Cargo.toml
├── Cargo.lock
├── shell.nix
└── README.md
```

The ground rules:

- Every crate has a clear job.
- Core logic doesn't know Slint exists.
- OS-specific code stays behind clear interfaces.
- New features should be easy to add.
- Practical beats clever. No abstraction just to look smart.

Storage needs to cover tasks, notes, preferences, reminders, and widget settings.

## Roadmap

Not a deadline. Phases can overlap or swap places. Scope creep isn't a feature, though this list sometimes disagrees.

### 1. Foundation
- [ ] Finish the move to Rust + Slint
- [ ] Set up the Cargo workspace
- [ ] Open the first Slint window
- [ ] Reusable components and design conventions
- [ ] Define domain and application boundaries
- [ ] Nix dev environment
- [ ] Document architecture and decisions

### 2. Design and main UI
- [ ] Colors, typography, spacing, themes
- [ ] Reusable UI components
- [ ] Main layout
- [ ] Sidebar and page routing
- [ ] Dashboard
- [ ] Try animations and UI customization

### 3. Everyday essentials
- [ ] Task management
- [ ] Notes and quick capture
- [ ] Daily planning and task organization
- [ ] Timers and reminders
- [ ] Reliable local storage

### 4. Desktop integration
- [ ] Floating window foundation
- [ ] Custom floating clock
- [ ] Pinned and sticky notes
- [ ] Pinned tasks and quick actions
- [ ] System tray
- [ ] Native notifications
- [ ] Check KDE Plasma compatibility
- [ ] Save widget positions and preferences

### 5. Better daily workflow
- [ ] Better daily overview and tasks
- [ ] More customization
- [ ] Startup reminders and session persistence
- [ ] Backup, import, export
- [ ] Better support across desktop environments

### 6. Extra stuff
- [ ] Configurable AI providers
- [ ] Voice interaction
- [ ] Document help
- [ ] Review privacy, security, and resource usage
- [ ] Improve based on feedback

## Dev journal

Where I write down what changed and why, so future me doesn't have to guess.

### November 2026: ayy wsp Slint

Baru started with Rust, Qt 6 Quick, QML, and CXX-Qt. After trying other options, I moved to Slint. I wanted native Rust desktop development, a more focused declarative UI, and a chance to build it modular.

- Slint replaces the Qt/QML UI, and CXX-Qt is dropped
- Rust stays as the foundation
- Modular Cargo workspace, with UI, application logic, domain, and platform code separated
- Linux and KDE Plasma come first

**Now:** new project structure, Rust + Slint build setup, first window, and the base for the new UI.

New entries cover the **date, milestone, decisions, challenges and fixes, and next steps**. Longer technical notes go in [`docs/development/`](docs/development/) (guess what? probably im not gonna write the docs because im lazy).

## Desktop support

> [!IMPORTANT]
> The focus is Linux, especially KDE Plasma on Wayland. Other desktops and operating systems depend on implementation and testing.

^^ ^^ ^^ Read the damn message up here ^^ ^^ ^^ 

Floating widgets should stay on top *where supported*. It depends on the OS, window manager, compositor, and window type. Sadly, there's no magic `z-index: 999999` here, and behavior won't be identical everywhere.

## Running it

You need the Rust toolchain (with Cargo), Slint, and Nix for the provided dev shell (Actually, you don't need nix for development, as long as you know the dependencies you're good).

```bash
git clone --branch development https://github.com/Aarchfel/Baru.git
cd Baru
nix-shell
cargo check --workspace
cargo run -p baru-desktop
```

> [!NOTE]
> The new workspace is still being set up, so these steps may change.

## Feedback

I maintain Baru independently. Ideas, bug reports, and discussions are welcome. Check existing issues before opening a new one. The architecture and scope are still moving.

This is a learning project, but I want it to be useful to people other than me, not just a repo with a nice README (yes probably it is just a repo with a nice README </3).

## License

[`Apache License 2.0`](LICENSE).

---

<div align="center">

**【 Do It, Learn It, Try It. 】**

*Your desktop, your workflow, your suspiciously long list of unfinished tasks.*

Made with curiosity, occasional frustration, and Rust by [**Aarchfel**](https://github.com/Aarchfel)<br>
<sub>Officially Started October 2026</sub>

</div>
