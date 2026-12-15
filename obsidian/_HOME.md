---
tags: [moc, home]
---

# gpui-mui — Knowledge Vault

A graph-linked tour of the codebase. **Start with the architecture flows**, then drill into packages, modules and patterns.

> **gpui-mui** is a Rust and Python codebase of 1 crate, 1 Python package and 43 source files. This vault maps its architecture, modules and conventions.

## 🧭 Start here — Architecture flows

- [[Package Dependency Flow]] — how the 2 packages of the repository depend on each other, from entry points down to shared foundations.

→ [[00-Architecture/_index|All architecture concepts]]

## 📦 Core

- [[01-Core/gpui-mui/_index|gpui-mui/]] — unofficial port of Material UI components to GPUI, with motion from GPUI Kinetic.
- [[01-Core/gpui-mui-python/_index|gpui-mui/]] — weekly check: is a newer release out of what this repository follows?

## 🔌 External Integrations

→ [[03-Integrations/_index|All integrations]] — gpui_kit.

## 🛠️ Operations

→ [[05-Operations/_index|All operations]] — Build and Test, CI Workflow (ci.yml), CI Workflow (upstream.yml), From Push to Release, Testing.

## 🎯 Reading paths

**New contributor:** [[Package Dependency Flow]] → [[gpui-mui]] → [[Glyph]] → [[Build and Test]]
