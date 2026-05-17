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

## Experiment 2.2: Modifying the Websocket Port

In this experiment, I changed the websocket port from `2000` to `8080`. The server-side change is in `src/bin/server.rs`, specifically the `TcpListener::bind("127.0.0.1:8080")` call and the printed server address. The client-side change is in `src/bin/client.rs`, specifically the websocket URI `ws://127.0.0.1:8080` passed to `ClientBuilder::from_uri`. The websocket protocol is defined by the `ws://` URI used by the client and the websocket upgrade performed by `ServerBuilder::new().accept(socket)` on the server. Server and client must use the same host and port because the client opens its websocket connection to that exact endpoint. If only one side is changed, the client will try to connect to a port where no compatible websocket server is listening. After changing both sides, the same one-server and three-client test worked on port `8080`.

![Experiment 2.2 port 8080 output](assets/screenshots/experiment-2-2.png)

## Experiment 2.3: Small Changes, Add Information to Client

In this experiment, I modified the server so each broadcast message includes the sender socket address. The changed code is in `src/bin/server.rs` inside `handle_connection`, because that function already receives the `addr: SocketAddr` from `listener.accept()` and handles every incoming websocket message. Instead of broadcasting only the original text, the server now broadcasts `"{addr} says: {text}"`. This is the right place to make the change because the client does not know the TCP peer address that the server assigned to each connection. The client code can stay simple and only display whatever text the server broadcasts. During the test, each client received messages that included `127.0.0.1:<port>`, so the sender IP and port were visible in the terminal output.

![Experiment 2.3 sender information output](assets/screenshots/experiment-2-3.png)

## Commit and Pull Request Links

### Commits

- [Experiment 2.1: Original code, and how it run](https://github.com/A-Haekal-Alexander-Dinova-2406352424/module-10-broadcast-chat/commit/f84c6640246cb9e5fdaf5f59bed447fbdac28a53)
- [Experiment 2.2: Modifying port](https://github.com/A-Haekal-Alexander-Dinova-2406352424/module-10-broadcast-chat/commit/cf63a6885f6277978efa2bdcf02c7289108391c8)
- [Experiment 2.3: Small changes, add IP and Port](https://github.com/A-Haekal-Alexander-Dinova-2406352424/module-10-broadcast-chat/commit/949ae561a1f7cac0553a8a906bad9ebebee45895)

### Pull Requests

- [PR #1: Experiment 2.1: Original code, and how it run](https://github.com/A-Haekal-Alexander-Dinova-2406352424/module-10-broadcast-chat/pull/1)
- [PR #2: Experiment 2.2: Modifying port](https://github.com/A-Haekal-Alexander-Dinova-2406352424/module-10-broadcast-chat/pull/2)
- [PR #3: Experiment 2.3: Small changes, add IP and Port](https://github.com/A-Haekal-Alexander-Dinova-2406352424/module-10-broadcast-chat/pull/3)
