# app-library Specification

## Purpose

Keeps a list of the apps in each bottle, so one bottle can hold several apps that are each easy to find and start.

## Requirements

### Requirement: Show the main program
The system SHALL show the main program already set in Sikarugir as the first app of the bottle.

#### Scenario: Main program is set
- **WHEN** the user selects a bottle whose main program exists on its C: drive
- **THEN** that program is listed first, with no setup needed

#### Scenario: Main program is not set
- **WHEN** the bottle has no main program, or the file does not exist
- **THEN** no main program is listed

### Requirement: Add an app
The system SHALL let the user add an `.exe`, `.bat` or `.msi` file from the bottle's C: drive. The app is named after the file, without its extension.

#### Scenario: App added
- **WHEN** the user chooses a supported file on the bottle's C: drive
- **THEN** the app appears in that bottle's list, and is still there after a restart

#### Scenario: File is outside the bottle
- **WHEN** the user chooses a file that is not on this bottle's C: drive
- **THEN** nothing is added, and a message explains that the file must be on the bottle's C: drive

#### Scenario: App is already listed
- **WHEN** the user chooses a file that is already in the list
- **THEN** no duplicate is added, and the existing app is selected

#### Scenario: User cancels
- **WHEN** the user closes the file picker without choosing a file
- **THEN** the list does not change and no error is shown

### Requirement: Remove an app from the list
The system SHALL let the user remove an app they added. This MUST NOT delete the file. The main program cannot be removed.

#### Scenario: App removed
- **WHEN** the user removes an added app
- **THEN** it leaves the list and its file stays on the C: drive

### Requirement: Explain an empty bottle
The system SHALL offer to add an app when a bottle has none.

#### Scenario: No apps
- **WHEN** the selected bottle has no apps
- **THEN** the window says so and offers to add one

### Requirement: Survive a damaged list
The system SHALL still open when the saved app list is missing or damaged.

#### Scenario: Saved list is missing
- **WHEN** no saved list exists
- **THEN** the app opens with only main programs listed, and shows no warning

#### Scenario: Saved list is damaged
- **WHEN** the saved list cannot be read
- **THEN** the app opens with only main programs listed, keeps a copy of the damaged file, and warns the user
