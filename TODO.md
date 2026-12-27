# Egiteko

## Core
- [ ] Task model #model !high
  - [X] Define Task struct (15m)
  - [X] Define Priority enum (5m)
  - [ ] Define TaskStatus enum (5m)
  - [ ] Implement recursive time calculation (20m)
  - [ ] Write unit tests (15m)

- [ ] Markdown parser #parser !high requires:#model
  - [ ] Parse checkboxes (15m)
  - [X] Parse indentation (20m)
  - [ ] Parse time estimates (15m)
  - [ ] Parse priorities (10m)
  - [ ] Parse dependencies (20m)
  - [ ] Build task tree (30m)
  - [ ] Write parser tests (30m)
  
- [ ] Dependency resolver #resolver requires:#parser
  - [ ] Resolve task references (20m)
  - [ ] Detect circular dependencies (30m)
  - [ ] Calculate blocked status (15m)
  - [ ] Implement priority propagation (30m)

## CLI

- [ ] Basic CLI #cli !high requires:#parser
  - [ ] Setup clap (10m)
  - [ ] Implement tree rendering (30m)
  - [ ] Display progress indicators (20m)
  - [ ] Add terminal colors (15m)

- [ ] Session planning #planner requires:#resolver
  - [ ] Implement next command (20m)
  - [ ] Implement plan command (45m)
  - [ ] Implement fit strategy (30m)

## TUI

- [ ] Interactive interface #tui after:#cli
  - [ ] Setup ratatui (20m)
  - [ ] Implement keyboard navigation (30m)
  - [ ] Implement collapsible branches (30m)
  - [ ] Toggle task completion (20m)
  - [ ] Implement focus mode (30m)

## Backlog

- [ ] Source code TODO scanning !low
- [ ] Historical time tracking !backlog
- [ ] Custom themes !backlog
