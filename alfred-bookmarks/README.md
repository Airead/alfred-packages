# Alfred Bookmarks

An Alfred workflow to search bookmarks across Chrome, Safari, and Arc browsers.

## Features

- Search bookmarks from **Google Chrome**, **Safari**, and **Arc**
- Multi-profile support for Chrome and Arc
- Opens bookmarks in the original browser
- Alfred's built-in fuzzy matching on bookmark name, URL domain, and folder path

## Installation

1. Download the latest `.alfredworkflow` file from Releases
2. Double-click to install in Alfred
3. Use keyword `bm` to search bookmarks

## Building from Source

```bash
cd alfred-bookmarks
make release
make package
```

The generated `alfred-bookmarks.alfredworkflow` file can be installed by double-clicking.

## Safari Permissions

Safari bookmarks require **Full Disk Access** for Alfred:

1. Open **System Settings > Privacy & Security > Full Disk Access**
2. Add **Alfred** to the list
3. Restart Alfred

Without this permission, Safari bookmarks will be silently skipped.

## Usage

- Type `bm` followed by your search query
- Alfred filters bookmarks by name, URL domain, and folder path
- Select a bookmark to open it in its original browser

## Development

```bash
# Run tests
make test

# Build debug
make build

# Build release + package workflow
make package
```
