//! The server as a client drives it: through the protocol, over the standard streams and
//! over HTTP. Every reply of a tool is checked against the tool's output schema.

mod character;
mod client;
mod example;
mod games;
mod http;
mod mapped;
mod recording;
mod resources;
mod tools;
mod transports;
mod watch;
mod why;
