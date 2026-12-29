//! Turning Point's guest service: what Virtax tells of a machine's own captures and forks, passed to the supervisor.
//!
//! Virtax's worker waits up to 10 s for all services together, but init inside the machine gives each one 5 s and then
//! goes on without it. So this answers fast, and the host still checks in the fork that the hook got there.

use std::path::Path;

use tokio::net::UnixListener;
use tokio_stream::wrappers::UnixListenerStream;
use tonic::{Request, Response, Status};
use tp_contract::{Moment, Reply};

#[derive(Clone, PartialEq, Eq, prost::Message)]
pub struct ConfigureRequest {
    #[prost(string, tag = "1")]
    pub config: String,
    #[prost(string, tag = "2")]
    pub machine: String,
    #[prost(int32, tag = "3")]
    pub why: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, prost::Message)]
pub struct ConfigureAnswer {
    #[prost(bool, tag = "1")]
    pub configured: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, prost::Message)]
pub struct HookRequest {
    #[prost(int32, tag = "1")]
    pub moment: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, prost::Message)]
pub struct HookAnswer {
    #[prost(bool, tag = "1")]
    pub done: bool,
}

#[allow(clippy::all)]
pub mod wire {
    include!(concat!(env!("OUT_DIR"), "/virtax.init.Guest.rs"));
}

struct Told;

async fn pass(request: tp_contract::Request) -> bool {
    let passed = tokio::task::spawn_blocking(move || crate::ask(Path::new(crate::SOCKET), &request)).await;
    match passed {
        Ok(Ok(Reply::Done)) => true,
        _ => false,
    }
}

#[tonic::async_trait]
impl wire::guest_server::Guest for Told {
    async fn configure(&self, told: Request<ConfigureRequest>) -> Result<Response<ConfigureAnswer>, Status> {
        // Virtax can start this before the machine's own command listens. Init asks again, every 50 ms, only when the
        // answer is UNAVAILABLE; it takes any other for good, and then no hook is ever told.
        if pass(tp_contract::Request::Named { machine: told.into_inner().machine }).await {
            Ok(Response::new(ConfigureAnswer { configured: true }))
        } else {
            Err(Status::unavailable("the supervisor does not listen yet"))
        }
    }

    async fn hook(&self, told: Request<HookRequest>) -> Result<Response<HookAnswer>, Status> {
        let moment = moment(told.into_inner().moment).ok_or_else(|| Status::unimplemented("a hook we do not know"))?;
        Ok(Response::new(HookAnswer { done: pass(tp_contract::Request::Hook { moment }).await }))
    }
}

fn moment(number: i32) -> Option<Moment> {
    HOOKS.iter().find(|(wire, _)| *wire == number).map(|(_, moment)| *moment)
}

/// `virtax.init.Hook` in Virtax's own `init.proto`.
const HOOKS: [(i32, Moment); 3] = [(HOOK_BEFORE, Moment::BeforeCapture), (HOOK_START, Moment::AfterStartFromPoint), (HOOK_WAKE, Moment::AfterWake)];
const HOOK_BEFORE: i32 = 0;
const HOOK_START: i32 = 1;
const HOOK_WAKE: i32 = 2;

pub async fn serve(socket: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let _ = std::fs::remove_file(socket);
    let incoming = UnixListenerStream::new(UnixListener::bind(socket)?);
    tonic::transport::Server::builder()
        .add_service(wire::guest_server::GuestServer::new(Told))
        .serve_with_incoming(incoming)
        .await?;
    Ok(())
}
