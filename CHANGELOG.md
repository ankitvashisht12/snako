# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2024-XX-XX

### Added

- Initial release of Snako
- Classic snake gameplay mechanics
- Dynamite hazards with countdown timers
- Progressive difficulty scaling (speed increases as snake grows)
- Persistent high score tracking
- Cross-platform support (Linux, macOS, Windows)
- Multiple control schemes:
  - Arrow keys
  - WASD keys
  - Vi-style HJKL keys
- Menu screen with ASCII art title
- Pause functionality
- Game over screen with score summary
- Stats bar showing time, score, and high score

### Technical

- Built with Rust and Ratatui for terminal rendering
- Uses crossterm for cross-platform terminal support
- XDG-compliant data storage via directories crate
- Immediate-mode rendering for smooth gameplay

[Unreleased]: https://github.com/ankitvashisht12/snako/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ankitvashisht12/snako/releases/tag/v0.1.0
