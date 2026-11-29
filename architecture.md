# Architecture

## 1. Client-server architecture

```mermaid
flowchart LR
    A["Player A"] <-->|"TCP"| S["Server"]
    B["Player B"] <-->|"TCP"| S
```

## 2. Crates



```mermaid
flowchart TB
    client["client<br/>TUI and networking"]
    server["server<br/>matchmaking and game sessions"]
    shared["shared<br/>board rules and protocol types"]
    client -->|"depends on"| shared
    server -->|"depends on"| shared
```
## 3. Server topology

Client A and Client B are handled identically. Every arrow between server components is a channel, except "spawns".

```mermaid
flowchart LR
    CA["Client A"]
    CB["Client B"]
    subgraph Server["Server process"]
        ConnA["Connection handler A<br/>reader + writer"]
        M["Matchmaker actor<br/>pairs players"]
        S["Session actor<br/>owns the board"]
        ConnB["Connection handler B<br/>reader + writer"]
    end

    CA <-->|"TCP"| ConnA
    ConnA <-->|"create / join<br/>SessionHandle"| M
    M <-->|"create / join<br/>SessionHandle"| ConnB
    M -->|"spawns"| S
    ConnA <-->|"moves / updates"| S
    S <-->|"moves / updates"| ConnB
    ConnB <-->|"TCP"| CB
```
## 4. Game lifecycle

```mermaid
sequenceDiagram
    box rgba(80,140,255,0.15) Host's machine
        participant H as Host client
    end
    box rgba(150,150,150,0.20) Server
        participant HC as Host connection
        participant M as Matchmaker
        participant S as Session
        participant GC as Guest connection
    end
    box rgba(80,200,120,0.15) Guest's machine
        participant G as Guest client
    end

    H->>HC: CreateGame
    HC->>M: create
    M-->>H: GameCreated (join code)
    Note over HC: waiting, replies GameNotStarted to any input
    G->>GC: JoinGame (join code)
    GC->>M: join
    M->>S: spawn session
    M-->>HC: SessionHandle
    M-->>GC: SessionHandle
    S-->>H: GameStarted
    S-->>G: GameStarted

    loop players alternate turns until win, draw, or disconnect
        H->>HC: PlayMove
        HC->>S: PlayMove
        S-->>H: MovePlayed (board)
        S-->>G: MovePlayed (board)
        G->>GC: PlayMove
        GC->>S: PlayMove
        S-->>H: MovePlayed (board)
        S-->>G: MovePlayed (board)
    end

    S-->>H: GameOver
    S-->>G: GameOver
    Note over S: session ends, connections go back to requesting a session
```

## 5. Client screen states

Esc returns to the menu from any screen. A lost connection moves any online screen to Ended (only Lobby and Playing are drawn).

```mermaid
flowchart TB
    Menu["Menu"]
    Local["Local game"]
    Creating["Creating<br/>waiting for join code"]
    Waiting["Lobby<br/>showing join code"]
    Entering["Entering code"]
    Joining["Joining"]
    Playing["Playing"]
    Finished["Game over"]
    Ended["Ended<br/>opponent left or connection lost"]

    Menu -->|"Local game"| Local
    Menu -->|"Create online game"| Creating
    Menu -->|"Join online game"| Entering

    Creating -->|"GameCreated"| Waiting
    Waiting -->|"GameStarted"| Playing

    Entering -->|"Enter, valid code"| Joining
    Joining -->|"JoinFailed"| Entering
    Joining -->|"GameStarted"| Playing

    Playing -->|"GameOver"| Finished
    Playing -->|"OpponentDisconnected"| Ended
    Playing -->|"connection lost"| Ended
    Waiting -->|"connection lost"| Ended

    Finished -->|"Enter"| Menu
    Ended -->|"Enter"| Menu
```