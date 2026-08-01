# Android Device Manager Professional

## Project Overview

Develop a modern, fast, open-source desktop application for managing Android devices over ADB.

This application is **NOT** intended to be another generic ADB GUI. It should provide a polished, professional desktop experience focused on reliability, usability, and maintainability.

The application must work on:

- Windows
- macOS

Minimum supported Android version:

Android 7 (API 24)

Root is NOT required, but if the connected device has root access, additional features should automatically become available.

The application must use ADB only.

Fastboot, Recovery and other advanced features are intentionally OUT OF SCOPE for version 1.0.

---

# Primary Goals

Version 1.0 only focuses on four major modules:

1. Dashboard
2. Device Information
3. Application Manager
4. File Manager

Everything else should be designed so it can be added later without major refactoring.

---

# Technology Stack

Use ONLY the following technologies.

Backend

- Rust
- Tokio
- Tauri v2

Frontend

- React
- TypeScript
- Vite
- TailwindCSS
- shadcn/ui

State management

- Zustand

Do not use Electron.

Do not use Java.

Do not use JavaFX.

Do not use any runtime requiring Java.

---

# Design Principles

The application should feel similar to a professional IDE.

Examples of quality level:

- Visual Studio Code
- Android Studio
- GitHub Desktop

The UI must be clean, modern and responsive.

Avoid unnecessary animations.

Prioritize speed and simplicity.

---

# General Rules

All long-running operations must execute asynchronously.

The UI must never freeze.

Every operation must display progress when appropriate.

Every error must be translated into user-friendly messages.

Never expose raw ADB errors directly to users.

Code must be modular.

Code duplication should be avoided.

All business logic belongs in Rust.

React is only responsible for presentation.

---

# Dashboard

The dashboard is the application's home screen.

It should display:

Device connection status

Device name

Manufacturer

Model

Android Version

API Level

Serial Number

Root Status

Bootloader Status

Storage Summary

RAM Summary

Battery Summary

When no device is connected, show a friendly empty state.

---

# Device Information

Collect as much information as possible using stable ADB commands.

Display information in categorized sections.

General

Manufacturer

Brand

Model

Device

Codename

Board

Hardware

Android

Android Version

API Level

Build Number

Build Fingerprint

Security Patch

Kernel Version

CPU

Architecture

Supported ABIs

RAM

Total

Available

Storage

Total

Available

Battery

Status

Level

Temperature

Voltage

Health (when available)

Security

SELinux Status

Root Status

Bootloader Locked / Unlocked

---

# Application Manager

This is the most important module.

Load all installed applications.

Support:

System apps

User apps

Enabled apps

Disabled apps

Each application should display:

Icon

Application Name

Package Name

Version Name

Version Code

APK Path

APK Size

Enabled / Disabled

System / User

Actions:

Enable

Disable

Force Stop

Clear Cache

Uninstall for current user

Reinstall existing package

Search by package name

Search by application name

Filters:

System Apps

User Apps

Enabled

Disabled

Sorting:

Alphabetical

Package Name

Installation Time

Application details should open in a side panel or dialog.

---

# File Manager

Without root:

Allow browsing only accessible storage.

Examples:

/sdcard

/storage/emulated/0

With root:

Allow browsing the complete filesystem.

Features:

Browse folders

Open folders

Upload files

Download files

Delete files

Create folders

Refresh

Breadcrumb navigation

Address bar

Support drag and drop where possible.

---

# Root Support

Root must never be required.

If root exists:

Automatically enable advanced filesystem access.

Do not show unavailable features on non-root devices.

The application should detect root automatically.

---

# ADB

The application must detect ADB automatically.

Allow users to specify a custom ADB executable path.

Support reconnecting devices.

Support reconnect button.

Gracefully handle unauthorized devices.

Gracefully handle offline devices.

---

# User Interface

Left sidebar navigation.

Main content area.

Top toolbar.

Responsive layout.

Dark Mode

Light Mode

No outdated desktop UI styles.

No Java Swing appearance.

Modern typography.

Proper spacing.

Professional icons.

---

# Project Structure

Keep the project modular.

Suggested structure:

src/

components

pages

services

hooks

types

utils

src-tauri/

adb

device

apps

files

commands

main.rs

The architecture should remain clean and easy to extend.

---

# Coding Standards

Write production-quality code.

No quick hacks.

No unnecessary dependencies.

Use meaningful names.

Avoid giant files.

Keep components small.

Keep Rust modules focused.

Document important functions.

Follow best practices for both Rust and React.

---

# Performance

Startup should be fast.

Memory usage should remain low.

Avoid unnecessary re-renders.

Avoid blocking threads.

Avoid expensive polling.

Cache information when appropriate.

---

# Error Handling

Every operation should return structured errors.

Never crash because of malformed ADB output.

Gracefully recover whenever possible.

---

# Accessibility

Support keyboard navigation.

Support high DPI displays.

Support macOS Retina.

Support Windows scaling.

---

# Open Source

The project will be open source.

Structure the code for future contributors.

Keep the code readable.

---

# Out of Scope for Version 1.0

Do NOT implement:

Fastboot

Recovery

Wireless ADB

APK Analyzer

Performance Monitor

Screen Recording

Screenshot

Shell Console

Debloat Profiles

Plugin System

Multi-device support

OTA features

SQLite database

These features may be added in future versions.

---

# Final Objective

Build a stable, polished, production-quality Android desktop manager.

Focus on quality rather than quantity.

Every implemented feature should feel complete.

The goal is to become the best modern open-source Android desktop manager built with Rust and Tauri.
