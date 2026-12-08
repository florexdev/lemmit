 <div align="center">

# Lemmit

<img src="disc/logo.png" alt="Lemmit Logo" width="180">

**A Reddit-style desktop client for [lemmy.world](https://lemmy.world).**

Built with Tauri v2 for lower memory usage than Electron. Designed to run on Arch Linux as a lightweight desktop application.

Not affiliated with Reddit or the Lemmy project. All data comes from the publicly accessible Lemmy API provided by lemmy.world.

</div>

## Features

- **Account:** Login/logout (including 2FA), persistent sessions
- **Feeds:** Home (subscribed communities), Popular, Local, Saved; Hot / Active / New / Top (Day, Week, All) sorting
- **Interactions:** Upvote/downvote, save posts, delete your own content, nested comments and replies, comment sorting
- **Post creation:** Title, link/image, Markdown text, NSFW flag
- **Communities:** Community pages with banners, join/leave functionality, subscribed communities in the sidebar
- **Search:** Posts, communities and users
- **Profile and inbox:** User profiles, replies, unread notifications counter
- **Media:** Image and video support, NSFW image blurring
- **Themes:** Light and dark modes
- **Markdown:** Headings, lists, blockquotes, code blocks and images

### Not yet implemented

- Private messages
- Editing posts and comments
- Account registration (create your account on lemmy.world)
- Polls
- Multiple accounts

## Installation

### AUR (Arch Linux)

```bash
yay -S lemmit
# or
paru -S lemmit
```

### From source

```bash
sudo pacman -S --needed rust webkit2gtk-4.1 base-devel openssl librsvg
cargo install tauri-cli --locked

git clone https://github.com/florexdev/lemmit.git
cd lemmit
cargo tauri build --no-bundle
./src-tauri/target/release/lemmit
```

For development:

```bash
cargo tauri dev
```

The entire interface is contained in a single file: [`dist/index.html`](dist/index.html).

## Troubleshooting

- **White screen on Wayland/NVIDIA:** The application automatically sets `WEBKIT_DISABLE_DMABUF_RENDERER=1`. If the issue persists, try:

  ```bash
  WEBKIT_DISABLE_COMPOSITING_MODE=1 lemmit
  ```

- **Login issues:** Your account may need a verified email address.

## Privacy and Security

- The application only sends API requests to `lemmy.world` (enforced through Tauri permissions).
- Authentication tokens are stored in the application's local `localStorage`. Your password is never stored.
- Images and videos are loaded directly from the servers referenced by each post.

## License

[MIT](LICENSE)
