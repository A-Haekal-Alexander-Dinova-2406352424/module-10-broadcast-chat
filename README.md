# Module 10 Broadcast Chat

## Identity

Signature: **Haekal Alexander Dinova**

## Project Description

This repository contains Tutorial 2 for Module 10: Asynchronous Programming. The application is a terminal websocket broadcast chat with one server binary and one client binary.

## How to Run

Start the websocket server:

```bash
cargo run --bin server
```

Start a client in another terminal:

```bash
cargo run --bin client
```

Open three client terminals to reproduce the broadcast test manually.

## Experiment 2.1: Original Code of Broadcast Chat

In this experiment, I implemented the original broadcast chat structure from Comprehensive Rust. The server binds to `127.0.0.1:2000`, upgrades each TCP connection to a websocket connection, and uses a Tokio broadcast channel to distribute incoming text messages. The client connects to `ws://127.0.0.1:2000`, reads text from standard input, sends it to the server, and concurrently prints messages received from the server. When one client sends a message, the server receives it and publishes it through the broadcast channel. Every subscribed client receives the broadcast and prints the same message, including the client that originally sent it. The manual test used one server and three clients, and each client received all three messages.

![Experiment 2.1 broadcast chat output](assets/screenshots/experiment-2-1.png)

## Commit and Pull Request Links

The final commit and pull request links will be collected after all experiment pull requests are merged.
