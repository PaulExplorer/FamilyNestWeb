# FamilyNest

FamilyNest is a web-based application for creating and managing family trees. It is designed to be modular and can connect to various backend servers for data management.

> **Demo available!**
> The Supabase demo server is available as a website if you want to test FamilyNest before installing it on your own server.
> Visit the demo site here: **[https://familynest-web.vercel.app](https://familynest-web.vercel.app)**.

## Table of Contents

- [Features](#features)
- [Technologies](#technologies)
- [Getting Started](#getting-started)
  - [Option 1: Using a Demo Server](#option-1-using-a-demo-server)
  - [Option 2: Running Locally for Development](#option-2-running-locally-for-development)
- [Backend & Servers](#backend--servers)
  - [Example Servers](#example-servers)
  - [Creating Your Own Server](#creating-your-own-server)
- [Person Data Structure](#person-data-structure)
- [API Endpoint Guide](#api-endpoint-guide)
  - [`GET /`](#get)
  - [`GET /id/new`](#get-idnew)
  - [`GET /data`](#get-data)
  - [`POST /persons/batch`](#post-personsbatch)
  - [`POST /upload/<type>`](#post-uploadtype)
  - [Custom Headers](#custom-headers)
- [Contributing](#contributing)
- [Acknowledgements](#acknowledgements)
- [License](#license)

## Features

- Create, view, and edit family trees with an intuitive interface.
- Supports complex relationships like remarriage and consanguinity.
- Connects to different backend servers for flexible data storage.
- Responsive design for use on desktops, tablets, and mobile devices.
- Multi-language support with an integrated translation system.

## Technologies

- **Frontend**: Built with **Rust** compiled to **WASM (WebAssembly)** and **Vanilla JavaScript**.
- **Backend**: Can connect to any backend server that implements the [API specification](#api-endpoint-guide).

---

## Getting Started

### Option 1: Using a Demo Server

If you just want to use the application without hosting it yourself, you can find a [public demo server](#example-servers) and follow its instructions.

### Option 2: Running Locally for Development

To run the frontend interface locally, you'll need the following prerequisites installed:

- [Rust](https://www.rust-lang.org/tools/install)
- [trunk](https://trunkrs.dev/#install)

To run the frontend interface locally, follow these steps:

1.  Clone the repository:

    ```sh
    git clone https://github.com/PaulExplorer/FamilyNestWeb.git
    cd FamilyNestWeb
    ```

2.  **Important:** FamilyNest is only a frontend; it **requires a backend server** to function. For development, we recommend running `dev.py` in the **[JSON Server](https://github.com/PaulExplorer/FamilyNestServerJSON)** that a simple server and it's good for testing. Configure the frontend to connect to it during development, the frontend is already configured by default to connect to this development server.

3.  Start the frontend server for development:

    ```sh
    trunk serve
    ```

4.  Or, to build the optimized release version for production:
    ```sh
    trunk build --release -M
    ```

---

## Backend & Servers

### Example Servers

Example servers are provided in **separate repositories** to demonstrate backend implementation. Please refer to their respective documentation for setup instructions.

- **[Simple JSON Server](https://github.com/PaulExplorer/FamilyNestServerJSON)**: A basic server that uses a single JSON file for data storage. This is the easiest way to get started with development.
- **[Supabase Server](https://github.com/PaulExplorer/FamilyNestServerSupabase)**: A more advanced server that uses [Supabase](https://supabase.io/) for multi-user management, authentication, and collaboration.
- **[FamilyNestForDocker](https://github.com/PaulExplorer/FamilyNestForDocker)**: A self-hosted, Docker-ready server (SQLite by default, PostgreSQL optional) that ships a prebuilt frontend — the easiest way to run FamilyNest on your own machine.

### Creating Your Own Server

If you want to create your own custom server (e.g., using Node.js, Python, or another technology), you must implement the endpoints defined in the **[API Endpoint Guide](#api-endpoint-guide)**. Your server must send and receive data matching the **[Person Data Structure](#person-data-structure)**. The JSON server is the simplest example to follow.

---

## Person Data Structure

All person data exchanged with the server (e.g., in `GET /data` and `POST /persons/batch`) should follow this JSON structure.

A `Person` object has the following fields:

- `id` (number): The unique integer ID.
- `firstname` (string): The person's first name.
- `lastname` (string): The person's last name.
- `nickname` (string, optional): A nickname.
- `gender` (string): "M" (Male), "F" (Female), "U" (Unknown) or "O" (Other).
- `notes` (string, optional): Free-form text notes.
- `sources` (array of strings, optional): A list of source descriptions.
- `events` (object, optional): A map where keys are event types (e.g., "birth", "death") and values are an **array** of `LifeEvent` objects.
- `parents` (array of numbers, optional): A list of parent IDs.
- `spouses` (array of numbers, optional): A list of spouse IDs.
- `country` (string, optional): A country of residence or origin.
- `job` (string, optional): A job or occupation.
- `photo` (string, optional): A URL to a photo.
- `documents` (array of `Document`, optional): A list of associated documents.
- `version` (number): An internal version number for cache and conflict management.

### `LifeEvent` Structure

- `date` (object): A `FlexibleDate` object.
- `place` (object): A `Place` object.
- `note` (string, optional): A note specific to this event.

### `FlexibleDate` String

A string representing the date and its precision, e.g., "Nor. 2025-11-12". The precision can be "Nor." (Exact), "Ab." (About), "Bf." (Before), or "Aft." (After).

### `Place` Structure

- `name` (string, optional): The short name of the place.
- `display_name` (string): The full, formatted name of the place.
- `coord` (object, optional): A `Coord` object.

### `Coord` Structure

- `latitude` (number)
- `longitude` (number)

### `Document` Structure

- `name` (string): The display name for the document.
- `url` (string): The URL where the document can be accessed.

---

## API Endpoint Guide

All API requests are made to a base URL that you must define in `index.html` inside the `initConnection` function. The server must implement the following endpoints relative to that base URL.

### `GET /`

This is the root/health-check endpoint. The server should return a JSON response with its configuration and status.

**Response Fields:**

- `exist` (boolean): `true` if the family tree at this endpoint exists.
- `success` (boolean): `true` if the request was successful.
- `error` (string, optional): An error message, if any.
- `demo` (boolean): If `true`, editing is enabled in the UI without saving to the backend (demo mode).
- `file` (boolean): If `true`, file uploads are supported and enabled by the server.
- `editable` (boolean): If `true`, editing and saving are enabled.

### `GET /id/new`

Requests a new, unique ID from the server to create a new person.

**Response Fields:**

- `success` (boolean): `true` if the request is successful.
- `error` (string): An error message, if any.
- `id` (number): A unique integer ID for the new person.

### `GET /data`

Fetches the entire list of persons in the family tree.

**Response Fields:**

- `success` (boolean): `true` if the request is successful.
- `error` (string): An error message, if any.
- `data` (array): A list of `Person` objects (see [Person Data Structure](#person-data-structure)).

### `POST /persons/batch`

The primary endpoint for saving changes to the tree. It sends additions, modifications, and deletions in a single "batch" request.

**JSON Payload Fields:**

- `add` (array): A list of new `Person` objects to add.
- `modify` (array): A list of existing `Person` objects to update.
- `delete` (array): A list of person IDs (numbers) to delete.

**Response Fields:**

- `success` (boolean): `true` if the request is successful.
- `error` (string): An error message, if any.

### `POST /upload/<type>`

Uploads a file (`image` or `document`) to the server. The file should be sent in the request body (e.g., as `multipart/form-data`).

- `<type>` should be the string `image` or `document`.

**Response Fields:**

- `success` (boolean): `true` if the request is successful.
- `error` (string): An error message, if any.
- `filename` (string): The new filename or identifier for the uploaded file (if successful).
- `url` (string): The public-facing URL to access the file (if successful).

### Custom Headers

If your backend requires custom headers for authentication (e.g., CSRF tokens, API keys), you can add them by modifying the `additionalHeaders` object in `index.html`.

```html
<script>
  let additionalHeaders = {
    "X-CSRF-Token": "your-token-here",
    Authorization: "Bearer your-api-key",
  };
  // ... rest of the script
</script>
```

These headers will be included in all API requests made to the backend.

---

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request or open an issue for any bugs or feature requests.

## Acknowledgements

This project relies on the powerful graph layout capabilities of **Graphviz** to calculate the positions of individuals in the family tree. The rendering in the browser is made possible by **Viz.js**, a JavaScript port of Graphviz.

A huge thank you to the creators and maintainers of these tools for their significant contributions to the open-source community.

- [Graphviz](https://graphviz.org/)
- [Viz.js](https://github.com/mdaines/viz.js/)

## License

This project is licensed under the **AGPLv3 License**.
