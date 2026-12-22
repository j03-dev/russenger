# Russenger

**Russenger** is a Rust library that makes it easy to create Facebook Messenger bots. You can check out the documentation [here](https://docs.rs/russenger).

### Projects using *Russenger*:

- [ankamantatra-bot](https://github.com/j03-dev/ankamantatra-bot)
- [gemini-bot](https://github.com/j03-dev/gemini-bot)
- [examples](https://github.com/j03-dev/russenger/tree/main/examples)

## Features

- **ORM Integration:** Built-in support for [rusql-alchemy](https://github.com/j03-dev/rusql-alchemy).
- **Facebook Verify Token Support:** Automatically handles token verification at the `/webhook` endpoint when you start the application.
- **Response Types Supported**:
  - Text Messages
  - GenericModel
  - QuickReply
  - Media
  - Actions (e.g., TypingOn/TypingOff)
  - PersistentMenu

## Getting Started

### Install `cargo-generate`

```bash
cargo install cargo-generate
```

### Create a New Project

```bash
cargo generate --try-new-ui --git https://github.com/j03-dev/russenger
```

## Contributing

Feel free to contribute by fixing typos, improving documentation, or adding new features. Any help is appreciated!
