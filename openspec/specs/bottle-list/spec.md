# bottle-list Specification

## Purpose

Shows people the Sikarugir bottles they already have on their Mac, so they can pick one without searching in Finder.

## Requirements

### Requirement: Find existing bottles
The system SHALL list every Sikarugir bottle located directly inside `~/Applications/Sikarugir`, `~/Applications` or `/Applications`. A bottle is an app bundle that contains both the Sikarugir launcher and a C: drive.

#### Scenario: Bottles are present
- **WHEN** the app opens and the folders contain bottles
- **THEN** each bottle is listed once by name, in alphabetical order

#### Scenario: Other apps are ignored
- **WHEN** a folder contains an app bundle without the Sikarugir launcher or without a C: drive
- **THEN** that app is not listed

#### Scenario: A folder is missing or unreadable
- **WHEN** one of the folders does not exist or cannot be read
- **THEN** bottles from the other folders are still listed

### Requirement: Refresh the list
The system SHALL let the user refresh the bottle list without restarting the app.

#### Scenario: A bottle was added in Sikarugir
- **WHEN** the user creates a bottle in Sikarugir and then refreshes
- **THEN** the new bottle appears, and the selected bottle stays selected if it still exists

### Requirement: Explain an empty list
The system SHALL show a next step when no bottle is found.

#### Scenario: No bottles
- **WHEN** no bottle is found
- **THEN** the window says so, names the folders it looked in, and offers to refresh

### Requirement: Leave bottles unchanged
The system MUST NOT write to, move or delete any file inside a bottle.

#### Scenario: Browsing bottles
- **WHEN** the user lists bottles, or adds or removes apps
- **THEN** no file inside any bottle is changed by this app
