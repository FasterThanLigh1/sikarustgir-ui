# app-launching Specification

## Purpose

Starts and stops Windows apps through Sikarugir, so people never need a script or the command line.

## Requirements

### Requirement: Run an app
The system SHALL start the chosen app through the Sikarugir launcher inside its own bottle, when the user double-clicks it, presses Return on it, or uses the Run button.

#### Scenario: App starts
- **WHEN** the user runs an app
- **THEN** the window shows that it is starting, and then that the bottle is running

#### Scenario: App is already starting
- **WHEN** the user runs an app that is still starting
- **THEN** a second copy is not started

#### Scenario: A second app in the same bottle
- **WHEN** the user runs another app in a bottle that is already running
- **THEN** the second app also starts

### Requirement: Keep apps running after the window closes
The system MUST NOT stop Windows apps when this app quits.

#### Scenario: Quit while an app runs
- **WHEN** the user quits this app while a Windows app is open
- **THEN** the Windows app stays open, and its bottle shows as running the next time this app opens

### Requirement: Show the running state
The system SHALL show which bottles are running, including bottles that were started outside this app.

#### Scenario: Windows app closes by itself
- **WHEN** the last Windows app in a bottle closes
- **THEN** the bottle stops showing as running without a refresh, once Wine has shut down

### Requirement: Stop a bottle
The system SHALL let the user stop a running bottle, which closes every Windows app in it. It MUST ask for confirmation first, because unsaved work is lost.

#### Scenario: User confirms
- **WHEN** the user chooses Stop and confirms
- **THEN** every Windows app in that bottle closes, and other bottles are not affected

#### Scenario: User cancels
- **WHEN** the user chooses Stop and cancels
- **THEN** nothing is stopped

#### Scenario: Bottle does not stop
- **WHEN** the bottle is still running 10 seconds after the user confirms
- **THEN** a message says so and the user can try again

### Requirement: Explain a failed start
The system SHALL show a message next to the app when Sikarugir cannot start it, and let the user open the log. It MUST NOT rely on the launcher's exit code, because Sikarugir reports success even when it fails.

#### Scenario: File is missing
- **WHEN** the user runs an app whose file no longer exists
- **THEN** the message says the file is missing, and the app stays in the list

#### Scenario: Sikarugir reports an error
- **WHEN** the launcher reports a start error
- **THEN** the message says the app could not be opened, and offers the log

### Requirement: Explain an app that closes while opening
The system SHALL show a message next to an app that closes by itself within 30 seconds after it appeared, and let the user open the log.

#### Scenario: App crashes while opening
- **WHEN** an app starts and then closes by itself within 30 seconds
- **THEN** the message says it closed soon after it opened

#### Scenario: User stops the bottle
- **WHEN** an app closes within 30 seconds because the user stopped its bottle
- **THEN** no message is shown

### Requirement: Keep logs private
The system SHALL keep only the log of each app's latest run, on this Mac, and MUST NOT send logs anywhere.

#### Scenario: App is run again
- **WHEN** the user runs an app that already has a log
- **THEN** the new log replaces the old one
