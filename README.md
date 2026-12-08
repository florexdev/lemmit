 <div align="center">

# Lemmit

<img src="src-tauri/icons/icon.png" alt="Lemmit Logo" width="180">

**English | [Türkçe](README.tr.md)**

A Reddit-style desktop client for [lemmy.world](https://lemmy.world).

</div>

Lemmit is a desktop client for Lemmy users, designed to bring a Reddit-like experience to the desktop. It is built with Tauri v2, aiming to consume fewer system resources than Electron-based applications while remaining lightweight on Arch Linux.

> Lemmit is not affiliated with Reddit or the Lemmy project. All data is retrieved directly from lemmy.world.

## Features

- Reddit-like user interface.
- Browse Lemmy posts.
- Explore communities.
- Lightweight desktop application built with Tauri v2.
- AUR package for Arch Linux.
- Lower resource consumption compared to Electron-based applications.

## Not Yet Implemented

Lemmit is still under development. Some features are incomplete or planned for future releases.

## Installation

### From AUR

You can install Lemmit using an AUR helper:

```bash
yay -S lemmit
```

Or:

```bash
paru -S lemmit
```

### Building from Source

Make sure you have all the required dependencies installed.

Clone the repository:

```bash
git clone https://github.com/FlorexDev/lemmit.git
cd lemmit
```

Install dependencies:

```bash
npm install
```

Run the application in development mode:

```bash
npm run tauri dev
```

Build the application:

```bash
npm run tauri build
```

## Troubleshooting

If you encounter any issues:

1. Make sure you are using the latest version.
2. Check that all dependencies are installed correctly.
3. Run the application from a terminal to inspect error messages.
4. If the problem persists, open an issue on GitHub.

## Privacy and Security

Lemmit communicates directly with Lemmy servers. User data is not stored on separate Lemmit servers.

Your account information and other data are subject to the privacy and security policies of the Lemmy instance you connect to.

## License

This project is open source. See the `LICENSE` file in the repository for license information.

