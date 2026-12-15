# identity

---

## Project Architecture

This project follows the principles of **Clean Architecture** and **Domain-Driven Design (DDD)**. It strictly separates business logic from technical details such as databases, networking and the user interface, ensuring maintainability, scalability and testability.

### Dependency rule

Dependencies between layers are **unidirectional** and always point inwards, towards the domain:

```text
Presentation ──▶ Application ──▶ Domain
      │                               ▲
      └──────▶ Infrastructure ────────┘
```

* **`Domain`** depends on no other layer or external framework.
* **`Application`** depends only on `Domain`.
* **`Infrastructure`** implements the interfaces defined in `Application` and operates on `Domain` objects.
* **`Presentation`** is the application's entry point (the composition root): it assembles all layers through dependency injection.

---

### Layer structure

#### 1. `domain` (Business core)

Contains pure business rules and enterprise invariants, entirely independent of technical concerns such as SQL, HTTP and serialisation.

* **Aggregates**: clusters of entities and value objects that form a transactional consistency boundary, managed by an aggregate root.
* **Entities**: business objects with a unique identity and their own lifecycle.
* **Value Objects**: immutable objects defined solely by their attributes, encapsulating their own validation rules, for example `Email` or `Amount`.
* **Policies**: conditional business rules or encapsulated strategies, for example eligibility rules or discount calculations.
* **Domain Services**: cross-cutting business logic that does not naturally belong to a particular entity or aggregate.

#### 2. `application` (Orchestration and use cases)

Coordinates business scenarios by linking the domain and external services through abstractions.

* **Use Cases**: implement the application's business actions, including commands and queries. A use case receives input, loads aggregates through ports, executes domain logic and persists changes.
* **Ports and DTOs**:
  * *Ports (Rust traits)*: interfaces defining the application's requirements for the outside world, for example `UserRepository` or `NotificationSender`.
  * *Port DTOs*: simple data structures used to transfer information across the `application` layer boundary without exposing domain internals.

#### 3. `infrastructure` (Technical details and adapters)

Provides concrete implementations of the contracts defined by the `application` layer.

* **Adapters**: implementations of the `application` traits (ports), for example `PostgresUserRepository` or `SmtpEmailAdapter`.
* **Database and external-service access**: database connection-pool management, SQL and ORM queries, HTTP clients for third-party APIs, message brokers and technical configuration such as `DatabaseConfig`.

#### 4. `presentation` (Entry points and rendering)

Handles interactions with the outside world, including HTTP requests, asynchronous events and view rendering, and assembles the application at startup.

* **Bootstrap / composition root (`main.rs`)**: loads global configuration, initialises resources such as the database pool and injects dependencies.
* **Controllers**: HTTP/API entry points that validate incoming requests, call use cases and delegate response formatting.
* **Message handlers**: event or message-queue consumers that trigger use cases asynchronously.
* **Presenters**: transform results returned by use cases into view models or client-compatible responses.
* **HTML templates**: server-side rendering templates populated with data prepared by presenters.

### Typical execution flow

1. A request arrives at a **Controller** or **Message Handler** in `presentation`.
2. The controller converts the request into **Use Case** input in `application`.
3. The use case retrieves data through a **Port** implemented by an **Adapter** in `infrastructure`.
4. The use case invokes **Aggregates / Entities / Policies / Domain Services** in `domain` to apply business rules.
5. The use case saves state through a **Port** in `infrastructure`.
6. The result is passed to a **Presenter** in `presentation`, which creates the HTTP response or renders an **HTML Template**.
